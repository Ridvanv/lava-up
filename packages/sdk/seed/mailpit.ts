const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

interface MailpitSummary {
  readonly ID: string;
  readonly To: readonly { readonly Address: string }[];
}

function isSummaryList(value: unknown): value is { messages: MailpitSummary[] } {
  return typeof value === 'object' && value !== null && 'messages' in value && Array.isArray(value.messages);
}

function textOf(value: unknown): string {
  return typeof value === 'object' && value !== null && 'Text' in value && typeof value.Text === 'string'
    ? value.Text
    : '';
}

export async function activationToken(mailpitUrl: string, email: string): Promise<string> {
  for (let attempt = 0; attempt < 60; attempt += 1) {
    const list: unknown = await (
      await fetch(`${mailpitUrl}/api/v1/search?query=${encodeURIComponent(`to:${email}`)}`)
    ).json();
    const message = isSummaryList(list)
      ? list.messages.find((entry) => entry.To.some((to) => to.Address === email))
      : undefined;
    if (message !== undefined) {
      const body: unknown = await (await fetch(`${mailpitUrl}/api/v1/message/${message.ID}`)).json();
      const token = /#token=([A-Za-z0-9_-]+)/u.exec(textOf(body))?.[1];
      if (token !== undefined) {
        return token;
      }
    }
    await sleep(500);
  }
  throw new Error(`no activation email for ${email} in Mailpit (${mailpitUrl})`);
}
