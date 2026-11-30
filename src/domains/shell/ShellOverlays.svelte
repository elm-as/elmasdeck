<script lang="ts">
  import type { BookingRecord } from "../calendar/generated-types";
  import type { ConsoleGroupId } from "../consoles/console-types";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type { DocPageSummary } from "../docs/generated-types";
  import type { IncidentsSession } from "../infrastructure/incidents-session.svelte";
  import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
  import type { IssueRecord } from "../issues/generated-types";
  import type { AudioLevels } from "../media/audio-levels-session.svelte";
  import FloatingSpotifyBubble from "../media/FloatingSpotifyBubble.svelte";
  import type { MediaAction } from "../media/media-service";
  import type { NowPlayingDisplay } from "../media/now-playing-display";
  import type { NetlifySiteSummary } from "../netlify/netlify-types";
  import OnboardingModal from "../settings/OnboardingModal.svelte";
  import type { PreferencesSession } from "../settings/preferences-session.svelte";
  import type { FavoriteItem } from "../settings/preferences-types";
  import type { SettingsSession } from "../settings/settings-session.svelte";
  import type { SettingsCategoryId } from "../settings/settings-types";
  import AdcIntroSplash from "../tribute/AdcIntroSplash.svelte";
  import CommandPalette from "./CommandPalette.svelte";
  import NotificationsPopover from "./NotificationsPopover.svelte";
  import type { ActiveSection, SideAppId } from "./navigation-types";
  import type { WorkspaceSession } from "./workspace-session.svelte";

  interface Props {
    settings: SettingsSession;
    preferences: PreferencesSession;
    dataSources: DataSourceSession;
    incidents: IncidentsSession;
    workspace: WorkspaceSession;
    nowPlaying: NowPlayingDisplay;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    activeSideApp: SideAppId | null;
    issues?: readonly IssueRecord[];
    docPages?: readonly DocPageSummary[];
    bookings?: readonly BookingRecord[];
    isMainWebviewVisible: boolean;
    isNotificationsOpen: boolean;
    isOnboardingExtraOpen: boolean;
    isIntroSplashOpen: boolean;
    onCloseNotifications: () => void;
    onNavigate: (section: ActiveSection) => void;
    onOpenDocPage?: (pageId: string) => void;
    onCreateDocPage?: () => void;
    onOpenConnectedProject: (connectionId: string) => void;
    onNavigateInfraTab: (tab: InfrastructureTab) => void;
    onNavigateSettingsCategory: (cat: SettingsCategoryId) => void;
    onToggleSideApp: (app: SideAppId) => void;
    onMediaAction: (action: MediaAction) => void;
    onToggleSidebar: () => void;
    onOpenProjectSheet: (projectId: string) => void;
    onOpenSite: (site: NetlifySiteSummary) => void;
    onOpenConsole: (title: string, url: string, group: ConsoleGroupId) => void;
    onTriggerFavorite: (fav: FavoriteItem) => void;
    onOpenOnboarding: () => void;
    onCloseOnboarding: () => void;
    onReplayIntro?: () => void;
    onCloseIntroSplash: () => void;
    onRefresh: () => void;
  }

  let {
    settings,
    preferences,
    dataSources,
    incidents,
    workspace,
    nowPlaying,
    audioLevels,
    hasAudioSignal,
    activeSideApp,
    issues = [],
    docPages = [],
    bookings = [],
    isMainWebviewVisible,
    isNotificationsOpen,
    isOnboardingExtraOpen,
    isIntroSplashOpen,
    onCloseNotifications,
    onNavigate,
    onOpenDocPage,
    onCreateDocPage,
    onOpenConnectedProject,
    onNavigateInfraTab,
    onNavigateSettingsCategory,
    onToggleSideApp,
    onMediaAction,
    onToggleSidebar,
    onOpenProjectSheet,
    onOpenSite,
    onOpenConsole,
    onTriggerFavorite,
    onOpenOnboarding,
    onCloseOnboarding,
    onReplayIntro,
    onCloseIntroSplash,
    onRefresh,
  }: Props = $props();
</script>

<NotificationsPopover
  open={isNotificationsOpen}
  activeIncidents={incidents.activeIncidents}
  resolvedCount={incidents.resolvedIncidents.length}
  onClose={onCloseNotifications}
  onOpenIncidentsView={() => onNavigateInfraTab("incidents")}
  onClearResolved={() => incidents.clearResolved()}
/>

<CommandPalette
  open={settings.isCommandPaletteOpen}
  enabledModules={settings.enabledModules}
  workspaces={settings.workspaces}
  activeWorkspaceId={settings.settings.activeWorkspaceId}
  theme={settings.theme}
  connections={dataSources.connections}
  projects={workspace.projects}
  sites={workspace.netlify?.sites ?? []}
  adminPortals={workspace.adminPortals}
  activePorts={workspace.activePorts}
  detectedIdes={settings.detectedIdes}
  favorites={preferences.prefs.favorites}
  {issues}
  {docPages}
  {bookings}
  onClose={() => settings.closeCommandPalette()}
  onSelectSection={onNavigate}
  {onOpenDocPage}
  {onCreateDocPage}
  {onOpenConnectedProject}
  {onNavigateInfraTab}
  {onNavigateSettingsCategory}
  {onToggleSideApp}
  {onToggleSidebar}
  onSelectWorkspace={(id) => void settings.setActiveWorkspace(id)}
  onToggleTheme={() => void settings.toggleTheme()}
  {onRefresh}
  onOpenOnboarding={onOpenOnboarding}
  onOpenTribute={onReplayIntro}
  onOpenProject={onOpenProjectSheet}
  {onOpenSite}
  onOpenConsole={(title, url, grp) => onOpenConsole(title, url, grp)}
  {onTriggerFavorite}
/>

<OnboardingModal
  open={(settings.needsOnboarding || isOnboardingExtraOpen) && !isIntroSplashOpen}
  session={settings}
  canDismiss={!settings.needsOnboarding}
  onClose={onCloseOnboarding}
  onCompleted={() => {
    onCloseOnboarding();
  }}
/>

<FloatingSpotifyBubble
  display={nowPlaying}
  {audioLevels}
  {hasAudioSignal}
  visible={settings.enabledModules.spotify &&
    activeSideApp !== "spotify" &&
    !settings.needsOnboarding &&
    !isOnboardingExtraOpen &&
    !isIntroSplashOpen}
  compactHidden={isMainWebviewVisible}
  {onMediaAction}
  onOpen={() => onToggleSideApp("spotify")}
/>

<AdcIntroSplash open={isIntroSplashOpen} onComplete={onCloseIntroSplash} />
