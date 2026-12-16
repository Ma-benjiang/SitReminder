import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles/tokens.css";
import "./styles/base.css";
import { PetWidgetView } from "./views/PetWidgetView";
import { StandPromptView } from "./views/StandPromptView";
import { ToastView } from "./views/ToastView";
import { StatsView } from "./views/StatsView";
import { SettingsView } from "./views/SettingsView";
import { MainWindowView } from "./views/MainWindowView";
import { OnboardingView } from "./views/OnboardingView";
import type { ThemeMode } from "./types";
import { applyTheme } from "./utils/theme";

const params = new URLSearchParams(window.location.search);
const view = params.get("view") ?? "main";
const rawTheme = params.get("theme");
const initialTheme: ThemeMode =
  rawTheme === "dark" || rawTheme === "light" ? rawTheme : "system";

document.documentElement.classList.add(`view-${view}`);
const platformHint =
  (navigator as Navigator & { userAgentData?: { platform?: string } })
    .userAgentData?.platform ??
  navigator.platform ??
  navigator.userAgent;
if (/Mac/i.test(platformHint) || /Mac/i.test(navigator.userAgent)) {
  document.documentElement.classList.add("platform-macos");
} else if (/Win/i.test(platformHint) || /Win/i.test(navigator.userAgent)) {
  document.documentElement.classList.add("platform-windows");
}
applyTheme(initialTheme);

function RootView() {
  switch (view) {
    case "minibar":
      return <PetWidgetView />;
    case "prompt":
      return <StandPromptView />;
    case "toast":
      return <ToastView />;
    case "onboarding":
      return <OnboardingView />;
    case "settings":
      return <SettingsView />;
    case "stats":
      return <StatsView />;
    case "main":
    default:
      return <MainWindowView />;
  }
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <RootView />
  </StrictMode>
);
