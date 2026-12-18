package core

import (
	"fmt"
	"os"
	"runtime"
	"strconv"
	"strings"
)

const capNetAdminBit = 12

// detectTUNCapability checks whether the current container/process environment
// has both /dev/net/tun access and Linux CAP_NET_ADMIN, which are required to
// run Concord's built-in TUN transparent gateway.
func detectTUNCapability() (bool, string) {
	if runtime.GOOS != "linux" {
		return false, fmt.Sprintf("TUN transparent gateway requires a Linux container (current: %s)", runtime.GOOS)
	}
	return checkTUNCapability("/dev/net/tun", "/proc/self/status")
}

func checkTUNCapability(tunDevPath, procStatusPath string) (bool, string) {
	var missing []string

	if err := checkTUNDevice(tunDevPath); err != nil {
		missing = append(missing, err.Error())
	}

	statusBytes, err := os.ReadFile(procStatusPath)
	if err != nil {
		missing = append(missing, "cannot verify CAP_NET_ADMIN")
	} else if !parseCapEffHasNetAdmin(string(statusBytes)) {
		missing = append(missing, "NET_ADMIN capability")
	}

	if len(missing) > 0 {
		return false, "Missing " + strings.Join(missing, " and ")
	}
	return true, ""
}

func checkTUNDevice(tunDevPath string) error {
	info, err := os.Stat(tunDevPath)
	if err != nil {
		return fmt.Errorf("%s device", tunDevPath)
	}
	if info.IsDir() {
		return fmt.Errorf("%s device", tunDevPath)
	}
	// Try opening read-write to ensure device cgroup allows access inside Docker.
	// Opening /dev/net/tun without TUNSETIFF ioctl creates no interface.
	f, err := os.OpenFile(tunDevPath, os.O_RDWR, 0)
	if err != nil {
		return fmt.Errorf("%s access (%v)", tunDevPath, err)
	}
	_ = f.Close()
	return nil
}

// parseCapEffHasNetAdmin parses Linux /proc/<pid>/status and checks bit 12
// (CAP_NET_ADMIN) in the CapEff hex bitmask.
func parseCapEffHasNetAdmin(procStatus string) bool {
	for _, line := range strings.Split(procStatus, "\n") {
		if !strings.HasPrefix(line, "CapEff:") {
			continue
		}
		fields := strings.Fields(line)
		if len(fields) < 2 {
			return false
		}
		mask, err := strconv.ParseUint(fields[1], 16, 64)
		if err != nil {
			return false
		}
		return (mask & (1 << capNetAdminBit)) != 0
	}
	return false
}
