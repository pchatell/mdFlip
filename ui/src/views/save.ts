/**
 * The save of the displayed tab (#10): writes its edited text through the
 * gateway, then applies the result to the screen read at that moment, since
 * the reader may have typed or switched tabs while the file was written.
 */
import { afterSave, pendingSave, type Screen } from "../core";
import type { DocumentGateway } from "../gateways";

/**
 * Saves the displayed tab when it has unsaved changes; does nothing
 * otherwise. `read` gives the current screen, `write` replaces it.
 */
export async function saveDisplayed(
  gateway: DocumentGateway,
  read: () => Screen,
  write: (screen: Screen) => void,
): Promise<void> {
  const pending = pendingSave(read());
  if (pending === null) {
    return;
  }
  const result = await gateway.saveDocument(pending.id, pending.text);
  write(afterSave(read(), pending.id, pending.text, result));
}

/**
 * Runs `run` one call at a time. A call made while one runs is not dropped:
 * it runs once that one ends, however many calls came meanwhile, so Ctrl+S
 * held down writes twice at most and edits typed during a save get saved.
 */
export function oneAtATime(run: () => Promise<void>): () => Promise<void> {
  let running = false;
  let again = false;
  return async () => {
    if (running) {
      again = true;
      return;
    }
    running = true;
    try {
      do {
        again = false;
        await run();
      } while (again);
    } finally {
      running = false;
      again = false;
    }
  };
}
