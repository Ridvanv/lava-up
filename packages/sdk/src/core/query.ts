export type QueryValue = string | number | boolean | null | undefined | readonly (string | number | boolean)[];

export type QueryParams = { readonly [name: string]: QueryValue };

export function serializeQuery(params: QueryParams | undefined): string {
  if (params === undefined) {
    return '';
  }
  const search = new URLSearchParams();
  for (const name of Object.keys(params).sort()) {
    const value = params[name];
    if (value === undefined || value === null) {
      continue;
    }
    if (typeof value === 'object') {
      for (const item of value) {
        search.append(name, String(item));
      }
    } else {
      search.append(name, String(value));
    }
  }
  const text = search.toString();
  return text === '' ? '' : `?${text}`;
}
