// Made-up content, the same on every run: each screen shows the same words in every engine, so their
// screenshots can be compared.

const words = (
  "layout engine native view frame text wraps line flex row column grow shrink basis pixel grid " +
  "snap measure cache solve apply tree node root child parent style width height margin padding " +
  "border gap wrap align justify stretch center start end space between around evenly scroll " +
  "list card avatar photo price rating review cart order ship today tomorrow weekend coffee " +
  "morning evening music movie trip city river mountain beach friends family work release"
).split(" ")

const names = [
  "Ada Park", "Ben Okafor", "Chloé Martin", "Dmytro Shevchenko", "Elif Yılmaz", "Farah Haddad",
  "Gabriel Souza", "Hana Sato", "Ivan Petrov", "Jules Laurent", "Kwame Mensah", "Lena Fischer",
  "Mateo Rossi", "Nora Lindqvist", "Omar Farouk", "Priya Nair", "Quinn Murphy", "Rosa Delgado",
]

/** A number from `seed` that looks random and is the same every time. */
export function pick(seed: number, count: number): number {
  return ((seed * 2654435761) >>> 0) % count
}

/** About `length` characters of words. */
export function sentence(seed: number, length: number): string {
  const chosen: string[] = []
  let size = 0
  for (let index = 0; size < length; index += 1) {
    const word = words[pick(seed * 31 + index, words.length)]
    chosen.push(word)
    size += word.length + 1
  }
  const text = chosen.join(" ")
  return `${text[0].toUpperCase()}${text.slice(1)}.`
}

export function nameOf(seed: number): string {
  return names[pick(seed, names.length)]
}

export function handleOf(seed: number): string {
  return `@${nameOf(seed).split(" ")[0].toLowerCase()}${pick(seed, 90) + 10}`
}

const hues = [0xff6b6bff, 0xffa94dff, 0xffd43bff, 0x69db7cff, 0x38d9a9ff, 0x4dabf7ff, 0x748ffcff, 0xda77f2ff]

/** A colour for a placeholder photo or avatar. */
export function colorOf(seed: number): number {
  return hues[pick(seed, hues.length)]
}
