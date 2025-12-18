import { LitElement, html, css } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import { unsafeSVG } from 'lit/directives/unsafe-svg.js';

@customElement('base-icon')
export class BaseIcon extends LitElement {
  @property() name = '';
  @property() size: 'sm' | 'md' | 'lg' = 'md';
  @state() private svgContent = '';

  static styles = css`
    :host {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      color: currentColor;
    }

    svg {
      width: var(--icon-size);
      height: var(--icon-size);
      display: block;
    }

    :host([size='sm']) {
      --icon-size: 16px;
    }

    :host([size='md']) {
      --icon-size: 24px;
    }

    :host([size='lg']) {
      --icon-size: 32px;
    }
  `;

  async connectedCallback() {
    super.connectedCallback();
    await this.loadIcon();
  }

  async updated(changedProperties: Map<string, unknown>) {
    if (changedProperties.has('name')) {
      await this.loadIcon();
    }
  }

  private async loadIcon() {
    if (!this.name) return;

    try {
      const response = await fetch(`/assets/icons/${this.name}.svg`);
      if (response.ok) {
        const svgText = await response.text();
        // Extract just the inner content of the SVG
        const parser = new DOMParser();
        const doc = parser.parseFromString(svgText, 'image/svg+xml');
        const svgElement = doc.querySelector('svg');

        if (svgElement) {
          this.svgContent = svgElement.innerHTML;
        }
      }
    } catch (error) {
      console.error(`Failed to load icon: ${this.name}`, error);
    }
  }

  render() {
    return html`
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        ${unsafeSVG(this.svgContent)}
      </svg>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'base-icon': BaseIcon;
  }
}
