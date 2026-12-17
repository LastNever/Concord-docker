package store

import (
	"context"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestStoreProfilesAndBackupRoundTrip(t *testing.T) {
	st, err := New(t.TempDir())
	if err != nil {
		t.Fatalf("New store: %v", err)
	}

	p1, err := st.SaveProfile(ProfileMeta{Name: "Main", Type: "inline"}, "mode: rule\n", true)
	if err != nil {
		t.Fatalf("SaveProfile p1: %v", err)
	}
	p2, err := st.SaveProfile(ProfileMeta{Name: "Backup", Type: "inline"}, "mode: direct\n", false)
	if err != nil {
		t.Fatalf("SaveProfile p2: %v", err)
	}

	list, err := st.ListProfiles()
	if err != nil {
		t.Fatalf("ListProfiles: %v", err)
	}
	if list.ActiveID != p1.ID || len(list.Items) != 2 {
		t.Fatalf("unexpected list: active=%s count=%d", list.ActiveID, len(list.Items))
	}

	// Delete active -> falls back to p2
	if err := st.DeleteProfile(p1.ID); err != nil {
		t.Fatalf("DeleteProfile: %v", err)
	}
	list, _ = st.ListProfiles()
	if list.ActiveID != p2.ID || len(list.Items) != 1 {
		t.Fatalf("expected fallback to p2, got active=%s len=%d", list.ActiveID, len(list.Items))
	}

	// Backup export & import into a fresh store
	ov := DefaultOverrides()
	ov.Network.Enable = true
	if err := st.SaveOverrides(ov); err != nil {
		t.Fatalf("SaveOverrides: %v", err)
	}
	bundle, err := st.ExportBackup()
	if err != nil {
		t.Fatalf("ExportBackup: %v", err)
	}

	st2, err := New(t.TempDir())
	if err != nil {
		t.Fatalf("New st2: %v", err)
	}
	if err := st2.ImportBackup(bundle); err != nil {
		t.Fatalf("ImportBackup: %v", err)
	}
	list2, _ := st2.ListProfiles()
	if list2.ActiveID != p2.ID || len(list2.Items) != 1 {
		t.Fatalf("imported profiles mismatch: %+v", list2)
	}
	ov2, _ := st2.GetOverrides()
	if !ov2.Network.Enable {
		t.Fatalf("imported overrides lost network.enable")
	}
}

func TestParseSubscriptionUserinfo(t *testing.T) {
	info := ParseSubscriptionUserinfo("upload=1048576; download=2097152; total=10737418240; expire=1798761600")
	if info == nil {
		t.Fatal("expected parsed info")
	}
	if info.Upload != 1048576 || info.Download != 2097152 || info.Total != 10737418240 || info.Expire != 1798761600 {
		t.Fatalf("unexpected subscription info: %+v", info)
	}
	if ParseSubscriptionUserinfo("") != nil {
		t.Fatal("empty header should return nil")
	}
}

func TestFetchSubscription(t *testing.T) {
	ts := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Subscription-Userinfo", "upload=100; download=200; total=1000; expire=1800000000")
		w.Header().Set("Content-Disposition", `attachment; filename="MyAirport.yaml"`)
		_, _ = w.Write([]byte("mode: rule\nrules:\n  - MATCH,DIRECT\n"))
	}))
	defer ts.Close()

	res, err := FetchSubscription(context.Background(), ts.URL+"/sub", ts.Client())
	if err != nil {
		t.Fatalf("FetchSubscription failed: %v", err)
	}
	if res.SuggestedName != "MyAirport" {
		t.Errorf("SuggestedName = %q, want MyAirport", res.SuggestedName)
	}
	if res.Subscription == nil || res.Subscription.Total != 1000 {
		t.Errorf("Subscription = %+v, want total=1000", res.Subscription)
	}
}
