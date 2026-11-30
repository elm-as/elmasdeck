export type AdcBrandVariant = "mark" | "horizontal" | "divider" | "wordmark";

export interface AdcBrandAsset {
  readonly id: AdcBrandVariant;
  readonly label: string;
  readonly caption: string;
  readonly src: string;
}

export const ADC_TRIBUTE_META = {
  editionBadge: "Édition Anniversaire · ADC",
  eyebrow: "AVALONIA DEV COMMUNITY · PRÉSENTE",
  headline: "Joyeux Anniversaire Elmas !",
  subheadline: "Notre meilleur dev — offert par toute l'Avalonia Dev Community (ADC)",
  dedication: "ElmasDeck · Édition Anniversaire Elmas · From Data to Systems",
  signaturesWallPath: "/adc/signatures-wall.jpg",
  downloadFilename: "ADC-Anniversaire-Elmas-Signatures.jpg",
  brandAssets: [
    {
      id: "mark",
      label: "Emblème orbital ADC",
      caption: "Symbole officiel Avalonia Dev Community",
      src: "/adc/adc-mark.jpg",
    },
    {
      id: "horizontal",
      label: "Logo horizontal",
      caption: "Emblème + signature typographique ADC",
      src: "/adc/adc-logo-horizontal.jpg",
    },
    {
      id: "divider",
      label: "Lockup éditorial",
      caption: "Format séparateur pour en-têtes & plaques",
      src: "/adc/adc-logo-divider.jpg",
    },
    {
      id: "wordmark",
      label: "Typographie complète",
      caption: "avalonia · dev community",
      src: "/adc/adc-wordmark.jpg",
    },
  ] as readonly AdcBrandAsset[],
} as const;
