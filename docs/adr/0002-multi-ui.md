# ADR-002: Interface multi-backend

## Status

Accepted (19 décembre 2026)

## Context

Les applications ciblent Web, Desktop, Mobile, Native et Graphics. Un moteur graphique unique serait soit trop lourd, soit trop pauvre pour chaque plateforme.

## Decision

TORKITT fournit un modèle d'interface commun (composants, événements, navigation, état, styles) et des adaptateurs spécialisés : Web (React, Vue, Svelte, WASM), Desktop (Tauri, Qt, natif), Mobile (Android, iOS, Flutter), Native (Rust, C, C++), Graphics (wgpu, Vulkan, WebGPU), Custom.

## Alternatives

- Moteur de rendu propriétaire unique (approche « tout dessiner »).
- Support d'une seule technologie UI.

## Consequences

+ Les adaptateurs conservent les capacités natives de chaque plateforme.
- Le rendu n'est pas identique partout ; plusieurs adaptateurs à maintenir.

## Security Impact

Les adaptateurs Web doivent appliquer les protections habituelles (CSP, échappement, isolation).

## Performance Impact

L'abstraction doit rester mince pour ne pas pénaliser le rendu natif.

## Migration Strategy

Phase 6 : UI Model, puis adaptateurs Web, Desktop, Mobile.
