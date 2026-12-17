package server

import (
	"io"
	"net/http"
	"net/http/httputil"
	"net/url"
	"strings"
	"time"

	"github.com/gorilla/websocket"
)

var wsUpgrader = websocket.Upgrader{
	ReadBufferSize:  8192,
	WriteBufferSize: 8192,
	CheckOrigin: func(r *http.Request) bool {
		return true
	},
}

func (s *Server) newClashProxyHandler() http.Handler {
	target, _ := url.Parse("http://" + s.core.CoreAddr())
	rp := httputil.NewSingleHostReverseProxy(target)
	origDirector := rp.Director
	rp.Director = func(req *http.Request) {
		origDirector(req)
		req.URL.Path = strings.TrimPrefix(req.URL.Path, "/api/clash")
		if req.URL.Path == "" {
			req.URL.Path = "/"
		}
		if req.URL.RawPath != "" {
			req.URL.RawPath = strings.TrimPrefix(req.URL.RawPath, "/api/clash")
		}
		// Strip client token query param if present so internal auth is purely controlled by Go.
		q := req.URL.Query()
		q.Del("token")
		req.URL.RawQuery = q.Encode()

		req.Host = target.Host
		req.Header.Set("Authorization", "Bearer "+s.core.InternalSecret())
		req.Header.Del("Cookie")
	}
	rp.ErrorHandler = func(w http.ResponseWriter, _ *http.Request, err error) {
		writeError(w, http.StatusBadGateway, "concord core unreachable: "+err.Error())
	}

	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if websocket.IsWebSocketUpgrade(r) {
			s.proxyClashWebSocket(w, r)
			return
		}
		rp.ServeHTTP(w, r)
	})
}

func (s *Server) proxyClashWebSocket(w http.ResponseWriter, r *http.Request) {
	strippedPath := strings.TrimPrefix(r.URL.Path, "/api/clash")
	if strippedPath == "" {
		strippedPath = "/"
	}
	q := r.URL.Query()
	q.Del("token")

	upstreamURL := url.URL{
		Scheme:   "ws",
		Host:     s.core.CoreAddr(),
		Path:     strippedPath,
		RawQuery: q.Encode(),
	}

	reqHeader := http.Header{}
	reqHeader.Set("Authorization", "Bearer "+s.core.InternalSecret())

	dialer := websocket.Dialer{
		HandshakeTimeout: 10 * time.Second,
	}
	upstreamConn, resp, err := dialer.DialContext(r.Context(), upstreamURL.String(), reqHeader)
	if err != nil {
		status := http.StatusBadGateway
		if resp != nil && resp.StatusCode > 0 {
			status = resp.StatusCode
		}
		writeError(w, status, "concord websocket unreachable: "+err.Error())
		return
	}
	defer upstreamConn.Close()

	clientConn, err := wsUpgrader.Upgrade(w, r, nil)
	if err != nil {
		return
	}
	defer clientConn.Close()

	errCh := make(chan error, 2)
	go pumpWS(clientConn, upstreamConn, errCh)
	go pumpWS(upstreamConn, clientConn, errCh)
	<-errCh
}

func pumpWS(dst, src *websocket.Conn, errCh chan<- error) {
	for {
		mt, reader, err := src.NextReader()
		if err != nil {
			errCh <- err
			return
		}
		writer, err := dst.NextWriter(mt)
		if err != nil {
			errCh <- err
			return
		}
		if _, err := io.Copy(writer, reader); err != nil {
			_ = writer.Close()
			errCh <- err
			return
		}
		if err := writer.Close(); err != nil {
			errCh <- err
			return
		}
	}
}
