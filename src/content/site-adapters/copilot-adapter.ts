import type { SiteAdapter } from './adapter-interface';
import { insertTextCompat } from './adapter-interface';

/**
 * Microsoft 365 Copilot Chat (copilot.cloud.microsoft). The composer is a
 * Lexical editor; Lexical keeps its own state but listens to the native
 * `insertText` command, so the shared execCommand path works. Every turn is
 * one chat-message container holding the user's question and the reply.
 * The test IDs are the most stable hooks the page offers; class names are
 * generated and change between releases.
 */
export class CopilotAdapter implements SiteAdapter {
  readonly name = 'Microsoft 365 Copilot';

  getInputElement(): HTMLElement | null {
    return (
      document.querySelector<HTMLElement>('#m365-chat-editor-target-element') ||
      document.querySelector<HTMLElement>('[data-lexical-editor="true"][contenteditable="true"]')
    );
  }

  getResponseElements(): HTMLElement[] {
    return Array.from(document.querySelectorAll<HTMLElement>('[data-testid="markdown-reply"]'));
  }

  getUserMessageElements(): HTMLElement[] {
    return Array.from(document.querySelectorAll<HTMLElement>('[data-testid="chatQuestion"]'));
  }

  insertText(element: HTMLElement, text: string): void {
    insertTextCompat(element, text);
  }

  observeResponses(callback: (element: HTMLElement) => void): MutationObserver {
    const seen = new WeakSet<HTMLElement>();

    const observer = new MutationObserver(() => {
      for (const el of this.getResponseElements()) {
        if (!seen.has(el)) {
          seen.add(el);
          callback(el);
        }
      }
    });

    // The message list mounts only after the first send and is replaced when
    // switching conversations, so watch the whole body.
    observer.observe(document.body, { childList: true, subtree: true });
    return observer;
  }
}
