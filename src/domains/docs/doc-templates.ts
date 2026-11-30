import type { SaveDocBlockItem } from "./generated-types";

export interface DocTemplateSpec {
  id: string;
  label: string;
  title: string;
  summary: string;
  blocks: readonly SaveDocBlockItem[];
}

export const DOC_TEMPLATES: readonly DocTemplateSpec[] = [
  {
    id: "spec",
    label: "Spec Technique",
    title: "Spec Technique",
    summary: "Contexte, architecture, critères et code",
    blocks: [
      { id: null, blockType: "heading1", content: "Contexte & objectif", checked: false },
      { id: null, blockType: "paragraph", content: "Décrire ici le besoin métier et le périmètre technique.", checked: false },
      { id: null, blockType: "heading2", content: "Architecture & contraintes", checked: false },
      { id: null, blockType: "bullet", content: "Séparation UI / logique / accès données", checked: false },
      { id: null, blockType: "heading2", content: "Critères de validation", checked: false },
      { id: null, blockType: "todo", content: "Tests unitaires passés", checked: false },
      { id: null, blockType: "code", content: "-- Requête ou exemple d'API", checked: false },
    ],
  },
  {
    id: "meeting",
    label: "Compte-rendu",
    title: "Compte-rendu de réunion",
    summary: "Ordre du jour, décisions et actions",
    blocks: [
      { id: null, blockType: "heading1", content: "Ordre du jour", checked: false },
      { id: null, blockType: "bullet", content: "Point avancement produit", checked: false },
      { id: null, blockType: "heading2", content: "Décisions retenues", checked: false },
      { id: null, blockType: "callout", content: "Résumer la décision clé validée.", checked: false },
      { id: null, blockType: "heading2", content: "Actions à suivre", checked: false },
      { id: null, blockType: "todo", content: "Assigner les prochaines tâches dans Plane", checked: false },
    ],
  },
  {
    id: "runbook",
    label: "Runbook Incident",
    title: "Runbook Incident",
    summary: "Symptôme, diagnostic SQL et résolution",
    blocks: [
      { id: null, blockType: "callout", content: "Symptôme observé & impact utilisateur.", checked: false },
      { id: null, blockType: "heading2", content: "Diagnostic rapide", checked: false },
      { id: null, blockType: "code", content: "SELECT * FROM audit_logs ORDER BY id DESC LIMIT 20;", checked: false },
      { id: null, blockType: "heading2", content: "Résolution & prévention", checked: false },
      { id: null, blockType: "todo", content: "Vérifier le retour à la normale", checked: false },
    ],
  },
];
