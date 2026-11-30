export type AppIconName =
  | "prev"
  | "play"
  | "pause"
  | "next"
  | "shuffle"
  | "repeat"
  | "repeat-one"
  | "close"
  | "external-link"
  | "refresh"
  | "plus"
  | "minimize"
  | "maximize"
  | "restore"
  | "arrow-up"
  | "arrow-down"
  | "arrow-left"
  | "arrow-right"
  | "chevron-left"
  | "chevron-right"
  | "chevron-down"
  | "calendar"
  | "search"
  | "settings"
  | "sun"
  | "moon"
  | "folder"
  | "check"
  | "command"
  | "workspace"
  | "overview"
  | "infrastructure"
  | "consoles"
  | "admins"
  | "netlify"
  | "cloud"
  | "projects"
  | "applications"
  | "health"
  | "spotify"
  | "discord"
  | "star"
  | "star-filled"
  | "bell"
  | "alert"
  | "terminal"
  | "git-branch"
  | "git-commit"
  | "sidebar-left"
  | "grid"
  | "kanban"
  | "grip"
  | "list"
  | "sliders"
  | "database"
  | "keyboard"
  | "info"
  | "globe"
  | "code"
  | "trash"
  | "history"
  | "download"
  | "eye"
  | "eye-off"
  | "filter"
  | "trending-up"
  | "trending-down"
  | "shield"
  | "users"
  | "package"
  | "chart"
  | "inbox"
  | "check-circle"
  | "x-circle"
  | "file-text"
  | "pin"
  | "copy"
  | "clock"
  | "sparkles"
  | "zoom-in"
  | "zoom-out";

export interface IconSpec {
  paths: readonly string[];
  filled?: boolean;
  viewBox?: string;
}

export const APP_ICONS: Record<AppIconName, IconSpec> = {
  prev: { filled: true, paths: ["M6 5h2.4v14H6z", "M18 5.5v13L8.8 12z"] },
  play: { filled: true, paths: ["M7 5.2v13.6L18.5 12z"] },
  pause: { filled: true, paths: ["M6.5 5h3.8v14H6.5z", "M13.7 5h3.8v14h-3.8z"] },
  next: { filled: true, paths: ["M15.6 5H18v14h-2.4z", "M6 5.5v13L15.2 12z"] },
  shuffle: { paths: ["M16 3h5v5", "M4 20L21 3", "M21 16v5h-5", "M15 15l6 6", "M4 4l5 5"] },
  repeat: {
    paths: ["M17 2l4 4-4 4", "M3 11v-1a4 4 0 0 1 4-4h14", "M7 22l-4-4 4-4", "M21 13v1a4 4 0 0 1-4 4H3"],
  },
  "repeat-one": {
    paths: [
      "M17 2l4 4-4 4",
      "M3 11v-1a4 4 0 0 1 4-4h14",
      "M7 22l-4-4 4-4",
      "M21 13v1a4 4 0 0 1-4 4H3",
      "M11 10.2l1.4-1.2V15",
      "M10.8 15h3",
    ],
  },
  close: { paths: ["M18 6L6 18", "M6 6l12 12"] },
  "external-link": {
    paths: ["M14 4h6v6", "M10 14L20 4", "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"],
  },
  refresh: { paths: ["M21 12a9 9 0 1 1-2.64-6.36", "M21 3v6h-6"] },
  plus: { paths: ["M12 5v14", "M5 12h14"] },
  minimize: { paths: ["M5 12h14"] },
  maximize: { paths: ["M5 5h14v14H5z"] },
  restore: { paths: ["M8 8h11v11H8z", "M5 16V5h11"] },
  "arrow-up": { paths: ["M12 19V5", "M5 12l7-7 7 7"] },
  "arrow-down": { paths: ["M12 5v14", "M19 12l-7 7-7-7"] },
  "arrow-left": { paths: ["M19 12H5", "M12 19l-7-7 7-7"] },
  "arrow-right": { paths: ["M5 12h14", "M12 5l7 7-7 7"] },
  "chevron-left": { paths: ["M15 18l-6-6 6-6"] },
  "chevron-right": { paths: ["M9 18l6-6-6-6"] },
  "chevron-down": { paths: ["M6 9l6 6 6-6"] },
  calendar: {
    paths: [
      "M4 5h16a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z",
      "M16 3v4",
      "M8 3v4",
      "M3 10h18",
    ],
  },
  search: { paths: ["M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z", "M21 21l-4.35-4.35"] },
  settings: {
    paths: [
      "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
      "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z",
    ],
  },
  sun: {
    paths: [
      "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
      "M12 2v2",
      "M12 20v2",
      "M4.93 4.93l1.41 1.41",
      "M17.66 17.66l1.41 1.41",
      "M2 12h2",
      "M20 12h2",
      "M6.34 17.66l-1.41 1.41",
      "M19.07 4.93l-1.41 1.41",
    ],
  },
  moon: { paths: ["M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"] },
  folder: {
    paths: ["M3 6a2 2 0 0 1 2-2h4.6l2 2.5H19a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6z"],
  },
  check: { paths: ["M20 6L9 17l-5-5"] },
  command: {
    paths: [
      "M18 3a3 3 0 0 0-3 3v12a3 3 0 0 0 3 3 3 3 0 0 0 3-3 3 3 0 0 0-3-3H6a3 3 0 0 0-3 3 3 3 0 0 0 3 3 3 3 0 0 0 3-3V6a3 3 0 0 0-3-3 3 3 0 0 0-3 3 3 3 0 0 0 3 3h12a3 3 0 0 0 3-3 3 3 0 0 0-3-3z",
    ],
  },
  workspace: { paths: ["M3 7l9-4 9 4-9 4-9-4z", "M3 12l9 4 9-4", "M3 17l9 4 9-4"] },
  overview: { paths: ["M4 4h7v6H4z", "M13 4h7v9h-7z", "M4 12h7v8H4z", "M13 15h7v5h-7z"] },
  infrastructure: {
    paths: [
      "M4 5h16a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z",
      "M4 13h16a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z",
      "M7 8h.01",
      "M7 16h.01",
    ],
  },
  consoles: {
    paths: [
      "M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5z",
      "M3 9h18",
      "M7 6h.01",
      "M10 6h.01",
    ],
  },
  admins: {
    paths: ["M12 3l7 3v5c0 4.5-3 8.4-7 10-4-1.6-7-5.5-7-10V6l7-3z", "M9.5 12l1.8 1.8L15 10"],
  },
  netlify: { paths: ["M12 3l9 9-9 9-9-9 9-9z", "M8.5 12h7", "M12 8.5v7"] },
  cloud: { paths: ["M17.5 19H7a4.5 4.5 0 0 1-.5-8.97A6 6 0 0 1 18.2 9a4.5 4.5 0 0 1-.7 10z"] },
  projects: {
    paths: ["M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z", "M3 10h18", "M9 10v9"],
  },
  applications: {
    paths: [
      "M5 4h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z",
      "M14 4h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1h-5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z",
      "M5 13h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1z",
      "M16.5 13v7",
      "M13 16.5h7",
    ],
  },
  health: { paths: ["M3 12h4l2.5-6 4 12 2.5-6H21"] },
  spotify: {
    paths: [
      "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
      "M8 10.5c2.6-.7 5.8-.5 8.2.8",
      "M8.6 13.4c2.1-.5 4.7-.4 6.6.7",
      "M9.2 16.2c1.6-.4 3.5-.2 5 .6",
    ],
  },
  discord: {
    paths: [
      "M8.5 7.5c2.2-.7 4.8-.7 7 0l.8-1.5c1.5.4 2.8 1.2 3.7 2.2 1.1 2.8 1.3 5.8.6 8.8-1.3 1-2.8 1.7-4.4 2l-.8-1.3",
      "M9 17.7l-.8 1.3c-1.6-.3-3.1-1-4.4-2-.7-3-.5-6 .6-8.8.9-1 2.2-1.8 3.7-2.2l.8 1.5",
      "M9.5 13a1 1 0 1 0 0 .01",
      "M14.5 13a1 1 0 1 0 0 .01",
    ],
  },
  star: {
    paths: ["M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"],
  },
  "star-filled": {
    filled: true,
    paths: ["M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"],
  },
  bell: { paths: ["M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9", "M13.73 21a2 2 0 0 1-3.46 0"] },
  alert: {
    paths: ["M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z", "M12 9v4", "M12 17h.01"],
  },
  terminal: { paths: ["M4 17l6-6-6-6", "M12 19h8"] },
  "git-branch": { paths: ["M6 3v12", "M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6z", "M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6z", "M18 9a9 9 0 0 1-9 9"] },
  "git-commit": { paths: ["M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z", "M3 12h6", "M15 12h6"] },
  "sidebar-left": { paths: ["M4 4h16a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z", "M9 4v16"] },
  grid: { paths: ["M3 3h7v7H3z", "M14 3h7v7h-7z", "M14 14h7v7h-7z", "M3 14h7v7H3z"] },
  kanban: {
    paths: [
      "M4 4h4v14H4z",
      "M10 4h4v10h-4z",
      "M16 4h4v16h-4z",
    ],
  },
  grip: {
    paths: [
      "M9 6h.01",
      "M15 6h.01",
      "M9 12h.01",
      "M15 12h.01",
      "M9 18h.01",
      "M15 18h.01",
    ],
  },
  list: { paths: ["M8 6h13", "M8 12h13", "M8 18h13", "M3 6h.01", "M3 12h.01", "M3 18h.01"] },
  sliders: { paths: ["M4 21v-7", "M4 10V3", "M12 21v-9", "M12 8V3", "M20 21v-5", "M20 12V3", "M1 14h6", "M9 8h6", "M17 16h6"] },
  database: { paths: ["M12 8c4.97 0 9-1.34 9-3s-4.03-3-9-3-9 1.34-9 3 4.03 3 9 3z", "M21 12c0 1.66-4 3-9 3s-9-1.34-9-3", "M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5"] },
  keyboard: { paths: ["M3 6h18a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1z", "M6 10h.01", "M10 10h.01", "M14 10h.01", "M18 10h.01", "M8 14h8"] },
  info: { paths: ["M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z", "M12 16v-4", "M12 8h.01"] },
  globe: { paths: ["M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z", "M2 12h20", "M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"] },
  code: { paths: ["M16 18l6-6-6-6", "M8 6l-6 6 6 6"] },
  trash: { paths: ["M3 6h18", "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6", "M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2"] },
  history: { paths: ["M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8", "M3 3v5h5", "M12 7v5l3 2"] },
  download: { paths: ["M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4", "M7 10l5 5 5-5", "M12 15V3"] },
  eye: { paths: ["M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z", "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z"] },
  "eye-off": {
    paths: [
      "M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94",
      "M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19",
      "M1 1l22 22",
    ],
  },
  filter: { paths: ["M22 3H2l8 9.46V19l4 2v-8.54L22 3z"] },
  "trending-up": { paths: ["M23 6l-9.5 9.5-5-5L1 18", "M17 6h6v6"] },
  "trending-down": { paths: ["M23 18l-9.5-9.5-5 5L1 6", "M17 18h6v-6"] },
  shield: { paths: ["M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"] },
  users: {
    paths: [
      "M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2",
      "M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
      "M23 21v-2a4 4 0 0 0-3-3.87",
      "M16 3.13a4 4 0 0 1 0 7.75",
    ],
  },
  package: {
    paths: [
      "M16.5 9.4l-9-5.19",
      "M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z",
      "M3.27 6.96L12 12.01l8.73-5.05",
      "M12 22.08V12",
    ],
  },
  chart: { paths: ["M3 3v18h18", "M18 17V9", "M13 17V5", "M8 17v-3"] },
  inbox: {
    paths: [
      "M22 12h-6l-2 3h-4l-2-3H2",
      "M5.45 5.11L2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z",
    ],
  },
  "check-circle": { paths: ["M22 11.08V12a10 10 0 1 1-5.93-9.14", "M22 4L12 14.01l-3-3"] },
  "x-circle": { paths: ["M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z", "M15 9l-6 6", "M9 9l6 6"] },
  "file-text": {
    paths: [
      "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z",
      "M14 2v6h6",
      "M16 13H8",
      "M16 17H8",
      "M10 9H8",
    ],
  },
  pin: { paths: ["M12 17v5", "M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16h14v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6a1 1 0 0 1 1-1h1V3H7v2h1a1 1 0 0 1 1 1z"] },
  copy: {
    paths: [
      "M9 9h11a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2z",
      "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1",
    ],
  },
  clock: { paths: ["M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z", "M12 6v6l4 2"] },
  sparkles: {
    paths: [
      "M12 3l1.6 4.4L18 9l-4.4 1.6L12 15l-1.6-4.4L6 9l4.4-1.6L12 3z",
      "M5 17l.9 2.1L8 20l-2.1.9L5 23l-.9-2.1L2 20l2.1-.9L5 17z",
      "M19 14l.8 1.8L21.5 16.5l-1.7.7L19 19l-.8-1.8-1.7-.7 1.7-.7L19 14z",
    ],
  },
  "zoom-in": {
    paths: [
      "M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z",
      "M21 21l-4.35-4.35",
      "M11 8v6",
      "M8 11h6",
    ],
  },
  "zoom-out": {
    paths: [
      "M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z",
      "M21 21l-4.35-4.35",
      "M8 11h6",
    ],
  },
};
