export const MATHLIVE_MODAL_CSS = `
  .ML__keyboard, math-virtual-keyboard {
    --keyboard-background: hsl(var(--muted)) !important;
    --keyboard-border: hsl(var(--border)) !important;
    --keyboard-toolbar-text: hsl(var(--foreground)) !important;
    --keyboard-toolbar-text-active: hsl(var(--primary)) !important;
    --keyboard-toolbar-background: hsl(var(--muted)) !important;
    --keyboard-toolbar-background-hover: hsl(var(--accent)) !important;
    --keyboard-toolbar-background-selected: hsl(var(--accent)) !important;
    --keyboard-horizontal-rule: 1px solid hsl(var(--border)) !important;

    --keycap-background: hsl(var(--background)) !important;
    --keycap-background-hover: hsl(var(--accent)) !important;
    --keycap-background-active: hsl(var(--accent)) !important;
    --keycap-background-pressed: hsl(var(--accent)) !important;
    --keycap-text: hsl(var(--foreground)) !important;
    --keycap-text-active: hsl(var(--foreground)) !important;
    --keycap-text-hover: hsl(var(--accent-foreground)) !important;
    --keycap-text-pressed: hsl(var(--accent-foreground)) !important;

    --keycap-secondary-background: hsl(var(--foreground) / 0.12) !important;
    --keycap-secondary-background-hover: hsl(var(--foreground) / 0.18) !important;
    --keycap-secondary-text: hsl(var(--foreground)) !important;
    --keycap-secondary-border: hsl(var(--border)) !important;
    --keycap-secondary-border-bottom: hsl(var(--border)) !important;

    --variant-panel-background: hsl(var(--popover)) !important;
    --variant-keycap-text: hsl(var(--popover-foreground)) !important;
    --variant-keycap-text-active: hsl(var(--accent-foreground)) !important;
    --variant-keycap-background-active: hsl(var(--accent)) !important;
  }

  math-field {
    --primary-color: hsl(var(--primary)) !important;
  }

  math-field::part(menu-toggle),
  math-field::part(virtual-keyboard-toggle) {
    color: hsl(var(--foreground)) !important;
  }

  math-field::part(menu-toggle):hover,
  math-field::part(virtual-keyboard-toggle):hover {
    color: hsl(var(--accent-foreground)) !important;
    background-color: hsl(var(--accent)) !important;
  }

  .ML__keyboard [data-tooltip]::after,
  [data-tooltip]::after {
    background: hsl(var(--popover)) !important;
    color: hsl(var(--popover-foreground)) !important;
    border: 1px solid hsl(var(--border)) !important;
    box-shadow: 0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1) !important;
    border-radius: var(--radius) !important;
  }

  math-field::part(ui-menu-container) {
    background-color: hsl(var(--popover)) !important;
    color: hsl(var(--popover-foreground)) !important;
    box-shadow: 0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1) !important;
    border: 1px solid hsl(var(--border)) !important;
    border-radius: var(--radius) !important;
  }

  math-field::part(menu-item):hover,
  math-field::part(menu-item):active,
  math-field::part(menu-item):focus {
    background-color: hsl(var(--accent)) !important;
    color: hsl(var(--accent-foreground)) !important;
    outline: none !important;
  }

  math-field::part(menu-divider) {
    border-bottom: 1px solid hsl(var(--border)) !important;
  }

  math-field::part(menu-item) {
    color: inherit !important;
  }

  .ML__keyboard [data-command*="delete"],
  .ML__keyboard [data-command*="commit"],
  .ML__keyboard [data-command*="moveTo"],
  .ML__keyboard [data-command*="shiftKeyboardLayer"],
  .ML__keyboard [data-command*="performWithFeedback"],
  .ML__keyboard .action {
    background: hsl(var(--foreground) / 0.12) !important;
    color: hsl(var(--foreground)) !important;
    border-color: hsl(var(--border)) !important;
    border-bottom-color: hsl(var(--border)) !important;
  }

  .ML__keyboard [data-command*="delete"]:hover,
  .ML__keyboard [data-command*="commit"]:hover,
  .ML__keyboard [data-command*="moveTo"]:hover,
  .ML__keyboard [data-command*="shiftKeyboardLayer"]:hover,
  .ML__keyboard [data-command*="performWithFeedback"]:hover,
  .ML__keyboard .action:hover {
    background: hsl(var(--foreground) / 0.18) !important;
  }

  .ML__keyboard [data-command*="delete"].is-active,
  .ML__keyboard [data-command*="delete"].is-pressed,
  .ML__keyboard [data-command*="commit"].is-active,
  .ML__keyboard [data-command*="commit"].is-pressed,
  .ML__keyboard [data-command*="moveTo"].is-active,
  .ML__keyboard [data-command*="moveTo"].is-pressed,
  .ML__keyboard [data-command*="shiftKeyboardLayer"].is-active,
  .ML__keyboard [data-command*="shiftKeyboardLayer"].is-pressed,
  .ML__keyboard [data-command*="performWithFeedback"].is-active,
  .ML__keyboard [data-command*="performWithFeedback"].is-pressed,
  .ML__keyboard .action.is-active,
  .ML__keyboard .action.is-pressed {
    background: hsl(var(--accent)) !important;
    color: hsl(var(--accent-foreground)) !important;
  }

  .math-modal-open .ML__keyboard,
  .math-modal-open math-virtual-keyboard {
    position: absolute !important;
    bottom: 0 !important;
    left: 0 !important;
    right: 0 !important;
    z-index: 50 !important;
    width: 100% !important;
  }

  .ML__keyboard [data-command*="moveToPreviousChar"] svg,
  .ML__keyboard [data-command*="moveToNextChar"] svg,
  .ML__keyboard [data-command*="moveToPreviousChar"] span,
  .ML__keyboard [data-command*="moveToNextChar"] span {
    transform: translateY(-3px) !important;
    display: inline-block;
  }
`;
