//go:build !windows

package core

import (
	"os"
	"syscall"
)

func sendReloadSignal(proc *os.Process) error {
	return proc.Signal(syscall.SIGHUP)
}

func sendGracefulStop(proc *os.Process) error {
	return proc.Signal(syscall.SIGTERM)
}
