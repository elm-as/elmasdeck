<script lang="ts">
  import type { CalendarSession } from "../calendar/calendar-session.svelte";
  import type { ConsoleGroupId } from "../consoles/console-types";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { DocsSession } from "../docs/docs-session.svelte";
  import FocusCockpitModal from "../focus/FocusCockpitModal.svelte";
  import type { FocusSession } from "../focus/focus-session.svelte";
  import type { IncidentsSession } from "../infrastructure/incidents-session.svelte";
  import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
  import type { IssuesSession } from "../issues/issues-session.svelte";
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
  import QuickCaptureModal from "./QuickCaptureModal.svelte";
  import type { WorkspaceSession } from "./workspace-session.svelte";

  interface Props {
    settings: SettingsSession;
    preferences: PreferencesSession;
    dataSources: DataSourceSession;
    incidents: IncidentsSession;
    workspace: WorkspaceSession;
    issuesSession: IssuesSession;
    docsSession: DocsSession;
    calendarSession: CalendarSession;
    focus: FocusSession;
    toasts: ToastController;
    nowPlaying: NowPlayingDisplay;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    activeSideApp: SideAppId | null;
    isMainWebviewVisible: boolean;
    isNotificationsOpen: boolean;
    isOnboardingExtraOpen: boolean;
    isIntroSplashOpen: boolean;
    isQuickCaptureOpen: boolean;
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
    onOpenQuickCapture: () => void;
    onCloseQuickCapture: () => void;
    onCompleteFocusIssue: (issueId: string) => Promise<void>;
    onAppendFocusNotes: (issueId: string, notes: string) => Promise<void>;
    onRefresh: () => void;
  }

  let {
    settings,
    preferences,
    dataSources,
    incidents,
    workspace,
    issuesSession,
    docsSession,
    calendarSession,
    focus,
    toasts,
    nowPlaying,
    audioLevels,
    hasAudioSignal,
    activeSideApp,
    isMainWebviewVisible,
    isNotificationsOpen,
    isOnboardingExtraOpen,
    isIntroSplashOpen,
    isQuickCaptureOpen,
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
    onOpenQuickCapture,
    onCloseQuickCapture,
    onCompleteFocusIssue,
    onAppendFocusNotes,
    onRefresh,
  }: Props = $props();

  let projectOptions = $derived([
    "Personnel",
    ...new Set([
      ...dataSources.connections.map((c) => c.name),
      ...workspace.projects.map((p) => p.name),
      ...issuesSession.issues.map((i) => i.projectKey),
    ].filter((n) => n && n !== "Personnel")),
  ]);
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
  issues={issuesSession.issues}
  docPages={docsSession.pages}
  bookings={calendarSession.bookings}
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
  onShellAction={(action) => (action === "focus" ? focus.openCockpit() : onOpenQuickCapture())}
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
    !isIntroSplashOpen &&
    !focus.isCockpitOpen &&
    !isQuickCaptureOpen}
  compactHidden={isMainWebviewVisible}
  {onMediaAction}
  onOpen={() => onToggleSideApp("spotify")}
/>

<FocusCockpitModal
  session={focus}
  issues={issuesSession.issues}
  {nowPlaying}
  {audioLevels}
  {hasAudioSignal}
  {toasts}
  {onMediaAction}
  onCompleteIssue={onCompleteFocusIssue}
  onAppendIssueNotes={onAppendFocusNotes}
/>

<QuickCaptureModal
  open={isQuickCaptureOpen}
  {projectOptions}
  onClose={onCloseQuickCapture}
  onCreateIssue={async (input) => {
    const created = await issuesSession.create(input);
    if (created) toasts.push({ tone: "ok", title: `${created.identifier} créée`, description: created.title });
  }}
  onCreateDoc={async (input) => {
    const created = await docsSession.createPage(input);
    if (created) {
      toasts.push({ tone: "ok", title: "Page Doc créée", description: created.page.title });
      onNavigate("docs");
    }
  }}
  onCreateBooking={async (input) => {
    const created = await calendarSession.addBooking(input);
    if (created) {
      toasts.push({ tone: "ok", title: "RDV planifié", description: `${created.dateIso} · ${created.startTime}` });
    }
  }}
/>

<AdcIntroSplash open={isIntroSplashOpen} onComplete={onCloseIntroSplash} />
