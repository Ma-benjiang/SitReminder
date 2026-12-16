import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { BarChart3, Compass, Settings } from "lucide-react";
import { useAppState } from "../hooks/useAppState";
import { getMessages } from "../i18n";
import { OnboardingView } from "./OnboardingView";
import { SettingsView } from "./SettingsView";
import { StatsView } from "./StatsView";

type TabKey = "stats" | "settings" | "onboarding";
type MainTabKey = "stats" | "settings";

function initialTab(): TabKey {
  const t = new URLSearchParams(window.location.search).get("tab");
  if (t === "onboarding") return "onboarding";
  if (t === "settings") return "settings";
  return "stats";
}

export function MainWindowView() {
  const snap = useAppState();
  const [tab, setTab] = useState<TabKey>(initialTab);
  const [returnTab, setReturnTab] = useState<MainTabKey>(() => {
    const t = initialTab();
    return t === "settings" ? "settings" : "stats";
  });

  useEffect(() => {
    const unlistenPromise = listen<string>("navigate-tab", (event) => {
      if (event.payload === "onboarding") {
        setTab("onboarding");
      } else if (event.payload === "settings") {
        setReturnTab("settings");
        setTab("settings");
      } else {
        setReturnTab("stats");
        setTab("stats");
      }
    });
    return () => {
      unlistenPromise.then((u) => u());
    };
  }, []);

  const onboardingCompleted = snap?.onboardingCompleted ?? false;

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.defaultPrevented) return;

      if (e.key === "Escape") {
        e.preventDefault();
        if (tab === "onboarding" && onboardingCompleted) {
          invoke("complete_onboarding").catch(console.error);
          setTab(returnTab);
        } else {
          invoke("hide_main_window").catch(console.error);
        }
        return;
      }

      if (e.metaKey || e.ctrlKey) {
        const k = e.key.toLowerCase();
        if (k === "w") {
          e.preventDefault();
          invoke("hide_main_window").catch(console.error);
        } else if (onboardingCompleted || tab !== "onboarding") {
          if (e.key === "," || e.key === "2") {
            e.preventDefault();
            setReturnTab("settings");
            setTab("settings");
          } else if (e.key === "1") {
            e.preventDefault();
            setReturnTab("stats");
            setTab("stats");
          }
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [tab, returnTab, onboardingCompleted]);

  const selectMainTab = (next: MainTabKey) => {
    setReturnTab(next);
    setTab(next);
  };

  if (tab === "onboarding") {
    return <OnboardingView onBackToMain={() => setTab(returnTab)} />;
  }

  const lang = snap?.settings.language ?? "zh";
  const m = getMessages(lang).mainTabs;

  return (
    <div
      style={{
        minHeight: "100vh",
        background: "var(--canvas)",
        display: "flex",
        flexDirection: "column",
      }}
    >
      {/* Top Linear segmented navigation bar */}
      <div
        style={{
          height: 44,
          padding: "0 20px",
          borderBottom: "1px solid var(--hairline)",
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          background: "var(--canvas)",
          flexShrink: 0,
        }}
      >
        <div
          role="tablist"
          aria-label="主视图切换"
          style={{
            display: "inline-flex",
            alignItems: "center",
            gap: 2,
            padding: 2,
            borderRadius: "var(--rounded-md)",
            background: "var(--surface-2)",
            border: "1px solid var(--hairline)",
          }}
        >
          <TabBtn
            active={tab === "stats"}
            onClick={() => selectMainTab("stats")}
            icon={<BarChart3 size={12.5} strokeWidth={1.8} />}
            label={m.stats}
          />
          <TabBtn
            active={tab === "settings"}
            onClick={() => selectMainTab("settings")}
            icon={<Settings size={12.5} strokeWidth={1.8} />}
            label={m.settings}
          />
        </div>

        <button
          type="button"
          className="btn-secondary"
          style={{ height: 26, padding: "0 10px", fontSize: 11.5 }}
          onClick={() => {
            setReturnTab(tab);
            setTab("onboarding");
          }}
        >
          <Compass size={12} strokeWidth={1.8} />
          <span>{m.guide}</span>
        </button>
      </div>

      {/* Tab panel */}
      <div style={{ flex: 1 }}>
        {tab === "stats" ? <StatsView embedded /> : <SettingsView embedded />}
      </div>
    </div>
  );
}

function TabBtn({
  active,
  onClick,
  icon,
  label,
}: {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  label: string;
}) {
  return (
    <button
      type="button"
      role="tab"
      aria-selected={active}
      className={`segment-btn${active ? " is-active" : ""}`}
      onClick={onClick}
      style={{ padding: "0 12px", gap: 6 }}
    >
      {icon}
      <span>{label}</span>
    </button>
  );
}
