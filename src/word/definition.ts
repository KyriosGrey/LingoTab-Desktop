// Словарная статья на странице слова: значения по частям речи, транскрипция, произношение.
import { computed, ref, watch } from "vue";
import type { IWordDefinition } from "../dictionary/wordEntry";
import { loadWordEntry } from "../dictionary/wordProvider";
import type { Settings } from "../settings";

// У слова с несколькими происхождениями (wine, bear, lead) словарь отдаёт части речи
// по каждому происхождению отдельно: Noun, Verb, Noun, Verb. Склеиваем одинаковые в одну
// вкладку: порядок — по первому появлению, значения — по порядку, без повторов.
function mergeSamePartsOfSpeech(entry: IWordDefinition): IWordDefinition {
  const meanings: IWordDefinition["meanings"] = [];
  for (const meaning of entry.meanings) {
    const same = meanings.find((m) => m.partOfSpeech === meaning.partOfSpeech);
    if (!same) {
      meanings.push({ ...meaning, definitions: [...meaning.definitions] });
      continue;
    }
    for (const def of meaning.definitions)
      if (!same.definitions.some((d) => d.definition === def.definition))
        same.definitions.push(def);
  }
  return { ...entry, meanings };
}

export function useWordDefinition(props: { word: string; settings: Settings }) {
  // Словарная статья: значения по частям речи, транскрипция, произношение.
  const definition = ref<IWordDefinition>();
  const isLoading = ref(false);
  const loadFailed = ref(false);
  const activeMeaningIndex = ref(0);
  let latestRequestedWord = "";

  async function loadDefinition() {
    const current = props.word;
    latestRequestedWord = current;
    definition.value = undefined;
    loadFailed.value = false;
    activeMeaningIndex.value = 0;
    if (!current) return;

    isLoading.value = true;
    try {
      const entries = await loadWordEntry(current, props.settings.dictionarySource);
      // Пока шла загрузка, могли выбрать другое слово — тогда этот ответ уже не нужен.
      if (latestRequestedWord !== current) return;
      definition.value = entries[0] && mergeSamePartsOfSpeech(entries[0]);
      loadFailed.value = !entries[0];
    }
    catch {
      if (latestRequestedWord === current) loadFailed.value = true;
    }
    finally {
      if (latestRequestedWord === current) isLoading.value = false;
    }
  }

  watch(
    [() => props.word, () => props.settings.dictionarySource],
    loadDefinition,
    { immediate: true },
  );

  // Тот же выбор, что в расширении (Phonetic.vue): лучше всего запись и со звуком, и с транскрипцией.
  const phonetic = computed(() => {
    const phonetics = definition.value?.phonetics ?? [];
    return phonetics.find((p) => p.audio && p.text)
      || phonetics.find((p) => p.audio)
      || phonetics.find((p) => p.text);
  });

  const activeMeaning = computed(() => definition.value?.meanings[activeMeaningIndex.value]);



  return { definition, isLoading, loadFailed, activeMeaningIndex, phonetic, activeMeaning };
}
