import { LitElement, html, css } from 'lit';
import { customElement, property, state, query } from 'lit/decorators.js';
import './base/base-icon';

@customElement('webrtc-player')
export class WebRtcPlayer extends LitElement {
  @property({ type: String }) whepUrl!: string;
  @property({ type: String }) cameraId!: string;

  @state() private loading = true;
  @state() private error?: string;
  @state() private reconnecting = false;

  @query('video') private videoElement?: HTMLVideoElement;

  private peerConnection?: RTCPeerConnection;
  private reconnectTimeout?: number;
  private maxReconnectAttempts = 5;
  private reconnectAttempt = 0;

  static styles = css`
    :host {
      display: block;
      width: 100%;
      height: 100%;
      position: relative;
    }

    video {
      width: 100%;
      height: 100%;
      object-fit: cover;
      background: var(--color-background);
      border-radius: var(--radius-md);
    }

    .loading-overlay,
    .error-overlay {
      position: absolute;
      top: 0;
      left: 0;
      right: 0;
      bottom: 0;
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      gap: var(--spacing-md);
      background: var(--color-background);
      border-radius: var(--radius-md);
      color: var(--color-text-secondary);
    }

    .error-overlay {
      background: rgba(220, 38, 38, 0.1);
      color: var(--color-danger);
    }

    .spinner {
      width: 40px;
      height: 40px;
      border: 3px solid var(--color-border);
      border-top-color: var(--color-primary);
      border-radius: 50%;
      animation: spin 1s linear infinite;
    }

    @keyframes spin {
      to {
        transform: rotate(360deg);
      }
    }

    .error-message {
      font-size: var(--font-size-sm);
      text-align: center;
      max-width: 80%;
    }

    .reconnect-text {
      font-size: var(--font-size-xs);
      opacity: 0.7;
    }
  `;

  async connectedCallback() {
    super.connectedCallback();
    await this.updateComplete;
    this.connect();
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    this.disconnect();
    if (this.reconnectTimeout) {
      window.clearTimeout(this.reconnectTimeout);
    }
  }

  private async connect() {
    try {
      this.loading = true;
      this.error = undefined;

      // Create RTCPeerConnection with STUN server for NAT traversal
      this.peerConnection = new RTCPeerConnection({
        iceServers: [{ urls: 'stun:stun.l.google.com:19302' }],
      });

      // Handle incoming media tracks
      this.peerConnection.ontrack = (event) => {
        if (this.videoElement && event.streams[0]) {
          this.videoElement.srcObject = event.streams[0];
          this.loading = false;
          this.reconnectAttempt = 0; // Reset on successful connection
        }
      };

      // Handle connection state changes
      this.peerConnection.onconnectionstatechange = () => {
        const state = this.peerConnection?.connectionState;

        if (state === 'failed' || state === 'disconnected' || state === 'closed') {
          this.handleConnectionFailure();
        }
      };

      // Add transceivers for receiving video and audio
      this.peerConnection.addTransceiver('video', { direction: 'recvonly' });
      this.peerConnection.addTransceiver('audio', { direction: 'recvonly' });

      // Create SDP offer
      const offer = await this.peerConnection.createOffer();
      await this.peerConnection.setLocalDescription(offer);

      // Wait for ICE gathering to complete
      await this.waitForIceGatheringComplete();

      // Send offer to WHEP endpoint
      const response = await fetch(this.whepUrl, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/sdp',
        },
        body: this.peerConnection.localDescription?.sdp,
      });

      if (!response.ok) {
        throw new Error(`WHEP request failed: ${response.status} ${response.statusText}`);
      }

      // Get SDP answer from server
      const answerSdp = await response.text();

      // Set remote description
      await this.peerConnection.setRemoteDescription({
        type: 'answer',
        sdp: answerSdp,
      });
    } catch (err) {
      console.error('WebRTC connection failed:', err);
      this.error = err instanceof Error ? err.message : 'Failed to connect to stream';
      this.loading = false;
      this.handleConnectionFailure();
    }
  }

  private waitForIceGatheringComplete(): Promise<void> {
    return new Promise((resolve) => {
      if (this.peerConnection?.iceGatheringState === 'complete') {
        resolve();
        return;
      }

      const checkState = () => {
        if (this.peerConnection?.iceGatheringState === 'complete') {
          this.peerConnection.removeEventListener('icegatheringstatechange', checkState);
          resolve();
        }
      };

      this.peerConnection?.addEventListener('icegatheringstatechange', checkState);

      // Fallback timeout in case ICE gathering takes too long
      setTimeout(() => {
        if (this.peerConnection) {
          this.peerConnection.removeEventListener('icegatheringstatechange', checkState);
        }
        resolve();
      }, 3000);
    });
  }

  private handleConnectionFailure() {
    if (this.reconnectAttempt < this.maxReconnectAttempts) {
      this.reconnecting = true;
      this.reconnectAttempt++;

      const delay = Math.min(1000 * Math.pow(2, this.reconnectAttempt - 1), 10000);

      this.reconnectTimeout = window.setTimeout(() => {
        this.disconnect();
        this.connect();
      }, delay);
    } else {
      this.error = 'Connection lost. Maximum reconnection attempts reached.';
      this.reconnecting = false;
    }
  }

  private disconnect() {
    if (this.peerConnection) {
      this.peerConnection.close();
      this.peerConnection = undefined;
    }

    if (this.videoElement) {
      this.videoElement.srcObject = null;
    }
  }

  render() {
    return html`
      <video autoplay playsinline muted></video>

      ${this.loading
        ? html`
            <div class="loading-overlay">
              <div class="spinner"></div>
              <span>Connecting to stream...</span>
              ${this.reconnecting
                ? html`
                    <span class="reconnect-text">
                      Reconnecting (attempt ${this.reconnectAttempt}/${this.maxReconnectAttempts})
                    </span>
                  `
                : ''}
            </div>
          `
        : ''}

      ${this.error && !this.reconnecting
        ? html`
            <div class="error-overlay">
              <base-icon name="alert" size="lg"></base-icon>
              <div class="error-message">${this.error}</div>
            </div>
          `
        : ''}
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'webrtc-player': WebRtcPlayer;
  }
}
