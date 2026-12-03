// A request that never resolves at all (rather than failing fast with an error status)
// would otherwise hang forever, since plain fetch() has no built-in timeout - this caps
// how long any single outgoing request is allowed to hang before it's treated as failed.
export const DEFAULT_FETCH_TIMEOUT_MS = 3000

// A signal passed in init cancels the request too (the card aborts a translation when the
// user moves on to the next word); it is chained into our own controller rather than replacing it.
export async function fetchWithTimeout(url: string, timeoutMs: number = DEFAULT_FETCH_TIMEOUT_MS, init?: RequestInit): Promise<Response> {
  const controller = new AbortController()
  const timeoutId = setTimeout(() => controller.abort(), timeoutMs)
  if (init?.signal?.aborted)
    controller.abort()
  init?.signal?.addEventListener('abort', () => controller.abort(), { once: true })

  try {
    return await fetch(url, { ...init, signal: controller.signal })
  }
  finally {
    clearTimeout(timeoutId)
  }
}

export function isTimeoutError(error: unknown): boolean {
  return error instanceof DOMException && error.name === 'AbortError'
}
