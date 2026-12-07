import {
  createExtension,
  createStore,
} from "../../editor/BlockNoteExtension.js";

export const FilePanelExtension = createExtension(({ editor }) => {
  const store = createStore<string | undefined>(undefined);

  function closeMenu() {
    store.setState(undefined);
  }

  return {
    key: "filePanel",
    store,
    mount({ signal }) {
      // NOTE: We intentionally do NOT subscribe to onChange or onSelectionChange here.
      // Hovering over the custom UI triggers meta-transactions (like SideMenu updates)
      // which cause editor.onChange to fire, immediately closing the panel.
      // The panel will close gracefully when the user clicks outside or presses Escape.
    },
    closeMenu,
    showMenu(blockId: string) {
      store.setState(blockId);
    },
  } as const;
});
