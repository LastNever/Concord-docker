package main

import (
	"context"
	"errors"
	"log"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/LastNever/concord-client/backend/internal/auth"
	"github.com/LastNever/concord-client/backend/internal/config"
	"github.com/LastNever/concord-client/backend/internal/core"
	"github.com/LastNever/concord-client/backend/internal/server"
	"github.com/LastNever/concord-client/backend/internal/store"
)

// Version is injected at build time via -ldflags "-X main.Version=...".
var Version = "dev"

func main() {
	log.SetFlags(log.LstdFlags | log.Lmsgprefix)
	log.SetPrefix("[concord-webui] ")

	cfg := config.LoadFromEnv(Version)

	st, err := store.New(cfg.StateDir)
	if err != nil {
		log.Fatalf("failed to initialize state store: %v", err)
	}

	authMgr, err := auth.NewManager(cfg.StateDir, cfg.WebSecret, cfg.NoAuth)
	if err != nil {
		log.Fatalf("failed to initialize auth manager: %v", err)
	}

	if !authMgr.AuthEnabled() {
		log.Println("WARNING: CONCORD_NO_AUTH=true — Web UI authentication is DISABLED.")
	} else if authMgr.GeneratedNew() {
		log.Println("=================================================================")
		log.Printf("  Generated initial Web UI secret: %s", authMgr.CurrentSecret())
		log.Printf("  Saved to: %s/web_secret", cfg.StateDir)
		log.Println("  Set CONCORD_WEB_SECRET env var to customize.")
		log.Println("=================================================================")
	} else if authMgr.FromEnv() {
		log.Println("Web UI authentication enabled (using CONCORD_WEB_SECRET).")
	} else {
		log.Printf("Web UI authentication enabled (loaded from %s/web_secret).", cfg.StateDir)
	}

	coreMgr, err := core.NewManager(cfg, st)
	if err != nil {
		log.Fatalf("failed to initialize core manager: %v", err)
	}

	startCtx, startCancel := context.WithTimeout(context.Background(), 20*time.Second)
	if checkRes, startErr := coreMgr.Start(startCtx); startErr != nil {
		log.Printf("WARNING: Concord core failed to start on boot: %v (Web UI will still start so you can fix configuration)", startErr)
		if checkRes != nil && checkRes.Error != "" {
			log.Printf("concord -t output: %s", checkRes.Error)
		}
	} else {
		log.Printf("Concord core started (version=%s, controller=%s)", coreMgr.Status().ConcordVersion, cfg.CoreAddr)
	}
	startCancel()

	coreMgr.StartAutoUpdater()

	srv, err := server.New(authMgr, st, coreMgr)
	if err != nil {
		log.Fatalf("failed to initialize HTTP server: %v", err)
	}

	httpServer := &http.Server{
		Addr:              cfg.ListenAddr,
		Handler:           srv.Handler(),
		ReadHeaderTimeout: 15 * time.Second,
	}

	go func() {
		log.Printf("Web UI & Control Plane listening on %s (version=%s)", cfg.ListenAddr, cfg.Version)
		if err := httpServer.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
			log.Fatalf("HTTP server error: %v", err)
		}
	}()

	sigCh := make(chan os.Signal, 1)
	signal.Notify(sigCh, syscall.SIGINT, syscall.SIGTERM)
	sig := <-sigCh
	log.Printf("received signal %s, shutting down gracefully...", sig)

	shutCtx, shutCancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer shutCancel()
	_ = httpServer.Shutdown(shutCtx)
	coreMgr.Close()
	log.Println("shutdown complete")
}
