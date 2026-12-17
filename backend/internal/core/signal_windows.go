//go:build windows

package core

import (
	"errors"
	"os"
)

var errReloadUnsupported = errors.New("SIGHUP is not supported on Windows")

func sendReloadSignal(_ *os.Process) error {
	return errReloadUnsupported
}

func sendGracefulStop(proc *os.Process) error {
	return proc.Kill()
}
