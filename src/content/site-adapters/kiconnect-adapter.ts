import type { SiteAdapter } from './adapter-interface';
import { insertTextCompat } from './adapter-interface';

/**
 * KI:connect.nrw (chat.kiconnect.nrw), the chat service of universities in
 * North Rhine-Westphalia. A Vue app: the composer is a plain textarea inside
 * the message form, and every turn is an `<article>`. The user's own turns
 * carry an action bar marked `chat-role="user"`; assistant turns have no
 * role marker, so they are told apart by that absence plus rendered markdown.
 */
export class KiConnectAdapter implements SiteAdapter {
  readonly name = 'KI:connect.nrw';

  getInputElement(): HTMLElement | null {
    return (
      document.querySelector<HTMLElement>('form textarea') ||
      document.querySelector<HTMLElement>('textarea')
    );
  }

  private articles(): HTMLElement[] {
    return Array.from(document.querySelectorAll<HTMLElement>('article'));
  }

  private isUserTurn(article: HTMLElement): boolean {
    return article.querySelector('[chat-role="user"]') !== null;
  }

  getResponseElements(): HTMLElement[] {
    return this.articles().filter(
      (article) =>
        !this.isUserTurn(article) && article.querySelector('.chat-markdown') !== null
    );
  }

  getUserMessageElements(): HTMLElement[] {
    return this.articles().filter((article) => this.isUserTurn(article));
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

    // The app has no <main>; the conversation lives in a scroll container
    // that is replaced when switching chats, so watch the whole body.
    observer.observe(document.body, { childList: true, subtree: true });
    return observer;
  }
}
