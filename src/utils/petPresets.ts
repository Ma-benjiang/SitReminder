import defaultPetUrl from "../assets/default-pet-sprite.png";
import frierenUrl from "../assets/pets/frieren.webp";
import hedgehogUrl from "../assets/pets/hedgehog.webp";
import labubuUrl from "../assets/pets/labubu.webp";
import mikuUrl from "../assets/pets/miku.webp";
import paimonUrl from "../assets/pets/paimon.webp";
import usagiUrl from "../assets/pets/usagi.webp";
import type { Language, PetPresetId } from "../types";

export interface PetPresetMeta {
  id: PetPresetId;
  url: string;
  labelZh: string;
  labelEn: string;
}

export const PET_PRESETS: readonly PetPresetMeta[] = [
  { id: "default", url: defaultPetUrl, labelZh: "小助手", labelEn: "Companion" },
  { id: "usagi", url: usagiUrl, labelZh: "乌萨奇", labelEn: "Usagi" },
  { id: "hedgehog", url: hedgehogUrl, labelZh: "小刺猬", labelEn: "Hedgehog" },
  { id: "labubu", url: labubuUrl, labelZh: "Labubu", labelEn: "Labubu" },
  { id: "miku", url: mikuUrl, labelZh: "初音未来", labelEn: "Miku" },
  { id: "paimon", url: paimonUrl, labelZh: "派蒙", labelEn: "Paimon" },
  { id: "frieren", url: frierenUrl, labelZh: "芙莉莲", labelEn: "Frieren" },
];

export function getPetPreset(id: string): PetPresetMeta {
  return PET_PRESETS.find((item) => item.id === id) ?? PET_PRESETS[0];
}

export function getPetPresetLabel(id: string, lang: Language): string {
  const meta = getPetPreset(id);
  return lang === "en" ? meta.labelEn : meta.labelZh;
}
