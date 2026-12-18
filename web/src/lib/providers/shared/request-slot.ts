/** One in-flight request per slot; a newer request aborts the older one. */
export class RequestSlot {
	#controller: AbortController | null = null;

	begin(): AbortSignal {
		this.#controller?.abort();
		this.#controller = new AbortController();

		return this.#controller.signal;
	}

	isCurrent(signal: AbortSignal): boolean {
		return this.#controller?.signal === signal && !signal.aborted;
	}

	abort(): void {
		this.#controller?.abort();
		this.#controller = null;
	}
}
