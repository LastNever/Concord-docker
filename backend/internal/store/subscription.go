package store

import (
	"context"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"path"
	"strconv"
	"strings"
	"time"
)

const maxSubscriptionBytes = 16 * 1024 * 1024 // 16 MiB

// FetchResult holds the downloaded subscription body and parsed headers.
type FetchResult struct {
	Content       string
	SuggestedName string
	Subscription  *SubscriptionInfo
}

// FetchSubscription downloads a Clash/Concord YAML profile from a URL and parses Subscription-Userinfo.
func FetchSubscription(ctx context.Context, rawURL string, client *http.Client) (*FetchResult, error) {
	parsed, err := url.Parse(strings.TrimSpace(rawURL))
	if err != nil || (parsed.Scheme != "http" && parsed.Scheme != "https") || parsed.Host == "" {
		return nil, fmt.Errorf("%w: subscription URL must be http or https", ErrInvalid)
	}
	if client == nil {
		client = &http.Client{Timeout: 30 * time.Second}
	}

	req, err := http.NewRequestWithContext(ctx, http.MethodGet, parsed.String(), nil)
	if err != nil {
		return nil, err
	}
	req.Header.Set("User-Agent", "clash-verge/v2.0.0 Concord-Docker/1.0")
	req.Header.Set("Accept", "application/yaml, text/yaml, text/plain, */*")

	resp, err := client.Do(req)
	if err != nil {
		return nil, fmt.Errorf("fetch subscription: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return nil, fmt.Errorf("subscription returned HTTP %d", resp.StatusCode)
	}

	limited := io.LimitReader(resp.Body, maxSubscriptionBytes+1)
	body, err := io.ReadAll(limited)
	if err != nil {
		return nil, fmt.Errorf("read subscription body: %w", err)
	}
	if len(body) > maxSubscriptionBytes {
		return nil, fmt.Errorf("subscription exceeds %d bytes limit", maxSubscriptionBytes)
	}
	if len(strings.TrimSpace(string(body))) == 0 {
		return nil, fmt.Errorf("subscription body is empty")
	}

	info := ParseSubscriptionUserinfo(resp.Header.Get("Subscription-Userinfo"))
	name := extractSuggestedName(resp.Header.Get("Content-Disposition"), parsed)

	return &FetchResult{
		Content:       string(body),
		SuggestedName: name,
		Subscription:  info,
	}, nil
}

// ParseSubscriptionUserinfo parses a Clash-style Subscription-Userinfo header.
// Example: "upload=12345; download=67890; total=10737418240; expire=1767225600"
func ParseSubscriptionUserinfo(header string) *SubscriptionInfo {
	header = strings.TrimSpace(header)
	if header == "" {
		return nil
	}
	var info SubscriptionInfo
	found := false
	for _, part := range strings.Split(header, ";") {
		kv := strings.SplitN(strings.TrimSpace(part), "=", 2)
		if len(kv) != 2 {
			continue
		}
		key := strings.ToLower(strings.TrimSpace(kv[0]))
		valStr := strings.TrimSpace(kv[1])
		val, err := strconv.ParseInt(valStr, 10, 64)
		if err != nil {
			// Sometimes providers emit floats like 1.07e+10
			if f, ferr := strconv.ParseFloat(valStr, 64); ferr == nil {
				val = int64(f)
			} else {
				continue
			}
		}
		switch key {
		case "upload":
			info.Upload = val
			found = true
		case "download":
			info.Download = val
			found = true
		case "total":
			info.Total = val
			found = true
		case "expire":
			info.Expire = val
			found = true
		}
	}
	if !found {
		return nil
	}
	return &info
}

func extractSuggestedName(contentDisposition string, parsedURL *url.URL) string {
	if contentDisposition != "" {
		for _, part := range strings.Split(contentDisposition, ";") {
			part = strings.TrimSpace(part)
			lower := strings.ToLower(part)
			if strings.HasPrefix(lower, "filename*=") {
				raw := strings.TrimSpace(part[len("filename*="):])
				if idx := strings.Index(raw, "''"); idx >= 0 {
					raw = raw[idx+2:]
				}
				if decoded, err := url.QueryUnescape(strings.Trim(raw, `"`)); err == nil && decoded != "" {
					return strings.TrimSuffix(strings.TrimSuffix(decoded, ".yaml"), ".yml")
				}
			}
			if strings.HasPrefix(lower, "filename=") {
				raw := strings.Trim(strings.TrimSpace(part[len("filename="):]), `"`)
				if raw != "" {
					return strings.TrimSuffix(strings.TrimSuffix(raw, ".yaml"), ".yml")
				}
			}
		}
	}
	base := path.Base(parsedURL.Path)
	if base != "" && base != "/" && base != "." {
		base = strings.TrimSuffix(strings.TrimSuffix(base, ".yaml"), ".yml")
		if base != "" {
			return base
		}
	}
	return parsedURL.Hostname()
}
