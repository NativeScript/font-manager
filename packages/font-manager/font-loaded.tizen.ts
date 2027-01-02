import { addFontFile } from '@nativescript/core/ui/styling/font-files.tizen';

/** NUI only knows the fonts it was given. */
export function fontLoaded(family: string, path: string, weight: number, italic: boolean): void {
  addFontFile(family, path, weight, italic);
}
