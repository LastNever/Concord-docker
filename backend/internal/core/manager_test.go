package core

import (
	"errors"
	"testing"
)

func TestParseCheckOutputWarnings(t *testing.T) {
	raw := `{"warnings":[{"level":"warning","code":"unknown_key","key":"foo","message":"ignored key foo"}]}`
	res := ParseCheckOutput(raw, nil)
	if !res.Valid {
		t.Fatalf("expected valid=true, got false: %+v", res)
	}
	if len(res.Warnings) != 1 || res.Warnings[0].Code != "unknown_key" {
		t.Fatalf("unexpected warnings: %+v", res.Warnings)
	}
}

func TestParseCheckOutputError(t *testing.T) {
	raw := `{"error":"invalid rule on line 12"}`
	res := ParseCheckOutput(raw, errors.New("exit status 1"))
	if res.Valid {
		t.Fatalf("expected valid=false")
	}
	if res.Error != "invalid rule on line 12" {
		t.Fatalf("error = %q, want invalid rule on line 12", res.Error)
	}
}
