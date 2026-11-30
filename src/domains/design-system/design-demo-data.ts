import type { StatusTone } from "./chart-theme";
import type { DataTableColumn, TableFilterOption } from "./table-types";
import { formatAbidjanDate, formatFcfa, maskSensitiveValue } from "./formatters";

export interface DemoKpiItem {
  id: string;
  label: string;
  value: string;
  delta: number;
  periodLabel: string;
  tone: "accent" | "ok" | "danger";
  sparkline: number[];
}

export type OrderStatus = "delivered" | "in_transit" | "escrow_funded" | "disputed";

export interface DemoOrderRow {
  id: string;
  buyerName: string;
  buyerPhoneRaw: string;
  district: string;
  deliveryMode: "Livreur DaloaMarket" | "Remise en main propre";
  amountFcfa: number;
  commissionFcfa: number;
  status: OrderStatus;
  statusLabel: string;
  createdAt: string;
  courierName: string;
  timeline: Array<{ at: string; label: string; done: boolean }>;
}

export const DEMO_KPIS: DemoKpiItem[] = [
  {
    id: "users",
    label: "Utilisateurs DaloaMarket",
    value: "198",
    delta: 12.4,
    periodLabel: "vs 30 j préc.",
    tone: "ok",
    sparkline: [148, 152, 155, 160, 164, 169, 173, 178, 184, 189, 194, 198],
  },
  {
    id: "listings",
    label: "Annonces actives",
    value: "856",
    delta: 8.1,
    periodLabel: "vs 30 j préc.",
    tone: "accent",
    sparkline: [720, 738, 749, 761, 775, 790, 804, 815, 829, 838, 847, 856],
  },
  {
    id: "revenue",
    label: "Revenus plateforme",
    value: formatFcfa(1250000),
    delta: 18.6,
    periodLabel: "commissions + boosts",
    tone: "ok",
    sparkline: [64, 71, 68, 82, 89, 95, 92, 108, 114, 119, 127, 134],
  },
  {
    id: "moderation",
    label: "À traiter",
    value: "6",
    delta: -25.0,
    periodLabel: "livreurs & litiges",
    tone: "danger",
    sparkline: [12, 11, 10, 11, 9, 9, 8, 8, 7, 7, 6, 6],
  },
];

export const DEMO_ACTIVITY_SERIES = {
  labels: [
    "01 Nov", "04 Nov", "07 Nov", "10 Nov", "13 Nov",
    "16 Nov", "19 Nov", "22 Nov", "25 Nov", "28 Nov",
  ],
  series: [
    { name: "Annonces créées", values: [22, 26, 24, 31, 35, 29, 38, 41, 36, 44], colorIndex: 1 as const },
    { name: "Inscriptions", values: [6, 8, 7, 11, 10, 9, 14, 13, 12, 16], colorIndex: 2 as const },
  ],
};

export const DEMO_ORDER_SLICES: Array<{ name: string; value: number; tone: StatusTone }> = [
  { name: "Livrées", value: 9, tone: "ok" },
  { name: "En livraison", value: 4, tone: "accent" },
  { name: "Escrow financé", value: 3, tone: "warn" },
  { name: "Litige ouvert", value: 1, tone: "danger" },
];

export const DEMO_TOP_DISTRICTS = [
  { label: "Lobia", value: 164 },
  { label: "Commerce", value: 142 },
  { label: "Tazibouo", value: 118 },
  { label: "Orly", value: 96 },
  { label: "Kennedy", value: 84 },
  { label: "Abattoir", value: 71 },
  { label: "Gbokora", value: 58 },
  { label: "Soleil", value: 49 },
];

export const DEMO_FUNNEL_STEPS = [
  { label: "Vues annonces", value: 1726 },
  { label: "Favoris ajoutés", value: 312 },
  { label: "Messages envoyés", value: 134 },
  { label: "Commandes", value: 17 },
];

export const DEMO_HEATMAP_DAYS = ["Dim", "Sam", "Ven", "Jeu", "Mer", "Mar", "Lun"];
export const DEMO_HEATMAP_HOURS = [
  "00h", "02h", "04h", "06h", "08h", "10h", "12h", "14h", "16h", "18h", "20h", "22h",
];
export const DEMO_HEATMAP_CELLS: Array<[number, number, number]> = DEMO_HEATMAP_DAYS.flatMap(
  (_, dayIdx) =>
    DEMO_HEATMAP_HOURS.map((__, hourIdx) => {
      const peak = hourIdx >= 4 && hourIdx <= 10 ? 18 : 4;
      const weekendBoost = dayIdx <= 1 ? 7 : 0;
      const value = peak + weekendBoost + ((dayIdx * 5 + hourIdx * 3) % 14);
      return [hourIdx, dayIdx, value] as [number, number, number];
    }),
);

export const ORDER_STATUS_FILTERS: TableFilterOption[] = [
  { value: "all", label: "Tous les statuts" },
  { value: "delivered", label: "Livrée" },
  { value: "in_transit", label: "En livraison" },
  { value: "escrow_funded", label: "Escrow financé" },
  { value: "disputed", label: "Litige" },
];

export const DEMO_ORDERS: DemoOrderRow[] = [
  {
    id: "ORD-2026-017",
    buyerName: "Kouassi Yao",
    buyerPhoneRaw: "07 48 92 12 34",
    district: "Tazibouo",
    deliveryMode: "Livreur DaloaMarket",
    amountFcfa: 85000,
    commissionFcfa: 4250,
    status: "in_transit",
    statusLabel: "En livraison",
    createdAt: "2026-11-28T07:45:00Z",
    courierName: "Bakayoko Moussa",
    timeline: [
      { at: "2026-11-28T07:12:00Z", label: "Commande confirmée & escrow financé", done: true },
      { at: "2026-11-28T07:38:00Z", label: "Colis récupéré par Bakayoko Moussa", done: true },
      { at: "2026-11-28T07:45:00Z", label: "En transit vers Tazibouo", done: false },
    ],
  },
  {
    id: "ORD-2026-016",
    buyerName: "Affoué Konan",
    buyerPhoneRaw: "05 64 11 89 02",
    district: "Lobia",
    deliveryMode: "Livreur DaloaMarket",
    amountFcfa: 145000,
    commissionFcfa: 7250,
    status: "delivered",
    statusLabel: "Livrée",
    createdAt: "2026-11-27T16:20:00Z",
    courierName: "Touré Ibrahim",
    timeline: [
      { at: "2026-11-27T14:05:00Z", label: "Escrow Wave vérifié", done: true },
      { at: "2026-11-27T15:10:00Z", label: "Prise en charge quartier Commerce", done: true },
      { at: "2026-11-27T16:20:00Z", label: "Livrée — fonds libérés au vendeur", done: true },
    ],
  },
  {
    id: "ORD-2026-015",
    buyerName: "Sébastien Gnahoré",
    buyerPhoneRaw: "01 42 77 30 18",
    district: "Commerce",
    deliveryMode: "Remise en main propre",
    amountFcfa: 32000,
    commissionFcfa: 1600,
    status: "escrow_funded",
    statusLabel: "Escrow financé",
    createdAt: "2026-11-27T11:15:00Z",
    courierName: "Non assigné",
    timeline: [
      { at: "2026-11-27T11:15:00Z", label: "Paiement bloqué en séquestre", done: true },
      { at: "2026-11-27T11:16:00Z", label: "Attente confirmation remise", done: false },
    ],
  },
  {
    id: "ORD-2026-014",
    buyerName: "Mariam Diallo",
    buyerPhoneRaw: "07 09 33 54 71",
    district: "Orly",
    deliveryMode: "Livreur DaloaMarket",
    amountFcfa: 210000,
    commissionFcfa: 10500,
    status: "disputed",
    statusLabel: "Litige",
    createdAt: "2026-11-26T18:40:00Z",
    courierName: "Koné Seydou",
    timeline: [
      { at: "2026-11-26T15:00:00Z", label: "Escrow financé (210 000 F)", done: true },
      { at: "2026-11-26T18:40:00Z", label: "Litige ouvert : article non conforme", done: true },
    ],
  },
  {
    id: "ORD-2026-013",
    buyerName: "Jean-Marc Bamba",
    buyerPhoneRaw: "05 01 88 24 65",
    district: "Kennedy",
    deliveryMode: "Livreur DaloaMarket",
    amountFcfa: 68500,
    commissionFcfa: 3425,
    status: "delivered",
    statusLabel: "Livrée",
    createdAt: "2026-11-25T13:50:00Z",
    courierName: "Bakayoko Moussa",
    timeline: [
      { at: "2026-11-25T11:20:00Z", label: "Commande créée", done: true },
      { at: "2026-11-25T13:50:00Z", label: "Livrée à Kennedy", done: true },
    ],
  },
  {
    id: "ORD-2026-012",
    buyerName: "Clarisse Zadi",
    buyerPhoneRaw: "07 77 19 43 90",
    district: "Abattoir",
    deliveryMode: "Livreur DaloaMarket",
    amountFcfa: 49000,
    commissionFcfa: 2450,
    status: "delivered",
    statusLabel: "Livrée",
    createdAt: "2026-11-24T10:05:00Z",
    courierName: "Touré Ibrahim",
    timeline: [
      { at: "2026-11-24T09:10:00Z", label: "Prise en charge vendeur", done: true },
      { at: "2026-11-24T10:05:00Z", label: "Livrée — commission créditée", done: true },
    ],
  },
];

const ORDER_STATUS_TONE: Record<OrderStatus, "ok" | "accent" | "warn" | "danger"> = {
  delivered: "ok",
  in_transit: "accent",
  escrow_funded: "warn",
  disputed: "danger",
};

export const DEMO_ORDER_COLUMNS: DataTableColumn<DemoOrderRow>[] = [
  {
    key: "id",
    label: "Commande",
    dataType: "text",
    sortable: true,
    mono: true,
    cellText: (row) => row.id,
    cellSubtext: (row) => row.deliveryMode,
  },
  {
    key: "buyerName",
    label: "Acheteur",
    dataType: "text",
    sortable: true,
    cellText: (row) => row.buyerName,
    cellSubtext: (row) => maskSensitiveValue(row.buyerPhoneRaw, "phone"),
  },
  {
    key: "district",
    label: "Quartier",
    dataType: "text",
    sortable: true,
    cellText: (row) => row.district,
  },
  {
    key: "status",
    label: "Statut",
    dataType: "text",
    sortable: true,
    cellText: (row) => row.statusLabel,
    badgeTone: (row) => ORDER_STATUS_TONE[row.status],
  },
  {
    key: "amountFcfa",
    label: "Montant",
    dataType: "number",
    sortable: true,
    align: "right",
    sortValue: (row) => row.amountFcfa,
    cellText: (row) => formatFcfa(row.amountFcfa),
  },
  {
    key: "createdAt",
    label: "Date (Abidjan)",
    dataType: "date",
    sortable: true,
    align: "right",
    sortValue: (row) => row.createdAt,
    cellText: (row) => formatAbidjanDate(row.createdAt, "datetime"),
  },
];
