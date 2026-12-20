# AudioEffectFilter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectFilter.xml)

Базовый класс для фильтров. Используйте эффекты, наследующие этот класс, вместо прямого использования его.

Фильтр управляет усилением частот, используя `cutoff_hz` в качестве порогового значения частоты. Фильтры могут помочь обеспечить пространство для каждого звука и создать интересные эффекты.
Существуют различные типы фильтров, наследующих этот класс:
Полочные фильтры: [AudioEffectLowShelfFilter](type-AudioEffectLowShelfFilter.md) и [AudioEffectHighShelfFilter](type-AudioEffectHighShelfFilter.md)
Полосовые и режекторные фильтры: [AudioEffectBandPassFilter](type-AudioEffectBandPassFilter.md), [AudioEffectBandLimitFilter](type-AudioEffectBandLimitFilter.md) и [AudioEffectNotchFilter](type-AudioEffectNotchFilter.md)
Фильтры нижних/верхних частот: [AudioEffectLowPassFilter](type-AudioEffectLowPassFilter.md) и [AudioEffectHighPassFilter](type-AudioEffectHighPassFilter.md)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Свойства

<a id="entry-a7db1b588add10"></a>

### `cutoff_hz`

Тип `float` · Запись `set_cutoff` · Чтение `get_cutoff` · По умолчанию `2000.0`

Частотный порог фильтра, в Гц. Значение может варьироваться от 1 до 20500.

<a id="entry-6cea8bb71ad39c"></a>

### `db`

Тип `int` · Запись `set_db` · Чтение `get_db` · Перечисление `AudioEffectFilter.FilterDB` · По умолчанию `0`

Крутизна кривой среза в дБ на октаву (удвоенная частота выше `cutoff_hz` или половина частоты ниже `cutoff_hz`), также известная как «порядок» фильтра. Более высокие порядки имеют более агрессивный срез.

<a id="entry-8fd3f6f0e7e366"></a>

### `gain`

Тип `float` · Запись `set_gain` · Чтение `get_gain` · По умолчанию `1.0`

Усиление частот, на которые воздействует фильтр. Это свойство доступно только для [AudioEffectLowShelfFilter](type-AudioEffectLowShelfFilter.md) и [AudioEffectHighShelfFilter](type-AudioEffectHighShelfFilter.md). Значение может варьироваться от 0 до 4.

<a id="entry-f3e93a5556bbc6"></a>

### `resonance`

Тип `float` · Запись `set_resonance` · Чтение `get_resonance` · По умолчанию `0.5`

Усиление на частоте, близкой к `cutoff_hz`, или непосредственно рядом с ней. Значение может варьироваться от 0 до 1.
Точное поведение зависит от выбранного типа фильтра:
- Для полочных фильтров: усиливает или маскирует порядок, увеличивая частоты непосредственно рядом с частотой `cutoff_hz` и уменьшая частоты на противоположной стороне.
- Для полосовых и режекторных фильтров: расширяет или сужает фильтр на частоте, близкой к `cutoff_hz`.
- Для фильтров нижних/верхних частот: увеличивает или уменьшает частоты на частоте, близкой к `cutoff_hz`.

## Константы и перечисления

<a id="entry-af15455843cc24"></a>

### `FILTER_6DB`

Значение `0` · Перечисление `FilterDB`

Срез на уровне 6 дБ на октаву. Одна октава — это удвоенная частота выше `cutoff_hz` или половина частоты ниже `cutoff_hz`.

<a id="entry-f64fc311c90d0b"></a>

### `FILTER_12DB`

Значение `1` · Перечисление `FilterDB`

Срез на уровне 12 дБ на октаву. Одна октава — это удвоенная частота выше `cutoff_hz` или половина частоты ниже `cutoff_hz`.

<a id="entry-7ebe472bfa4fdc"></a>

### `FILTER_18DB`

Значение `2` · Перечисление `FilterDB`

Срез на уровне 18 дБ на октаву. Одна октава — это удвоенная частота выше `cutoff_hz` или половина частоты ниже `cutoff_hz`.

<a id="entry-cab1526c6efdab"></a>

### `FILTER_24DB`

Значение `3` · Перечисление `FilterDB`

Срез на уровне 24 дБ на октаву. Одна октава — это удвоенная частота выше `cutoff_hz` или половина частоты ниже `cutoff_hz`.

## Дополнительные методы в дампе Windows

<a id="entry-1c7f640572bd9e"></a>

### `set_cutoff(freq: float) → void`

[audio_effect_filter.cpp, строка 113](../source/servers/252216ab3105ed.html#f4)

Записывает значение свойства `cutoff_hz`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b27758d0e9cf59"></a>

### `get_cutoff() → float`

[audio_effect_filter.cpp, строка 117](../source/servers/252216ab3105ed.html#f5)

Возвращает значение свойства `cutoff_hz`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-668c856d41eec5"></a>

### `set_resonance(amount: float) → void`

[audio_effect_filter.cpp, строка 121](../source/servers/252216ab3105ed.html#f6)

Записывает значение свойства `resonance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-144c64fb5dc5b7"></a>

### `get_resonance() → float`

[audio_effect_filter.cpp, строка 125](../source/servers/252216ab3105ed.html#f7)

Возвращает значение свойства `resonance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d0bfce71b962b5"></a>

### `set_gain(amount: float) → void`

[audio_effect_filter.cpp, строка 129](../source/servers/252216ab3105ed.html#f8)

Записывает значение свойства `gain`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b1ab647745ab26"></a>

### `get_gain() → float`

[audio_effect_filter.cpp, строка 133](../source/servers/252216ab3105ed.html#f9)

Возвращает значение свойства `gain`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ee1b7c98a4d867"></a>

### `set_db(amount: enum::AudioEffectFilter.FilterDB) → void`

[audio_effect_filter.cpp, строка 137](../source/servers/252216ab3105ed.html#f10)

Записывает значение свойства `db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-df4a73c558ad90"></a>

### `get_db() → enum::AudioEffectFilter.FilterDB`

[audio_effect_filter.cpp, строка 141](../source/servers/252216ab3105ed.html#f11)

Возвращает значение свойства `db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_filter.cpp](../source/servers/252216ab3105ed.html)
