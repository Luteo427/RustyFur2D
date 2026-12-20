# AudioEffectChorus

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectChorus.xml)

Добавляет эффект хоруса к аудиошине.
Создает впечатление наличия нескольких источников звука.

Эффект «хорус» создает множество копий исходного аудио (называемых «голосами») с вариациями высоты тона, накладывая их друг на друга, создавая впечатление, что звук исходит из нескольких источников. Это создает спектральное и пространственное движение.
Каждый голос воспроизводится через короткий промежуток времени после исходного аудио, управляемый `delay`. Внутренний низкочастотный осциллятор (LFO) управляет их высотой тона, а `depth` управляет максимальным значением LFO.
В реальном мире подобный эффект встречается в фортепиано, хорах и инструментальных ансамблях.
Этот эффект также может использоваться для расширения монофонического звука и придания цифровым звукам более естественного или аналогового качества.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)
- [Audio effects](../manual/tutorials/audio/audio_effects.html)

## Методы

<a id="entry-0033e03e9f3730"></a>

### `get_voice_cutoff_hz(voice_idx: int) → float`

[audio_effect_chorus.cpp, строка 243](../source/servers/0f16d7c454145c.html#f14)

Модификаторы `const`

Возвращает пороговое значение частоты низкочастотного фильтра для заданного параметра `voice_idx` в Гц. Частоты выше этого значения удаляются из голоса.

<a id="entry-e9d9c2baa26ce7"></a>

### `get_voice_delay_ms(voice_idx: int) → float`

[audio_effect_chorus.cpp, строка 196](../source/servers/0f16d7c454145c.html#f6)

Модификаторы `const`

Возвращает задержку заданного параметра `voice_idx` в миллисекундах по сравнению с исходным аудиосигналом.

<a id="entry-a63fdb40b831a9"></a>

### `get_voice_depth_ms(voice_idx: int) → float`

[audio_effect_chorus.cpp, строка 219](../source/servers/0f16d7c454145c.html#f10)

Модификаторы `const`

Возвращает глубину низкочастотного осциллятора заданного параметра `voice_idx` в миллисекундах.

<a id="entry-d94b6cc1e7e417"></a>

### `get_voice_level_db(voice_idx: int) → float`

[audio_effect_chorus.cpp, строка 231](../source/servers/0f16d7c454145c.html#f12)

Модификаторы `const`

Возвращает коэффициент усиления заданного параметра `voice_idx` в дБ.

<a id="entry-519f03d8ee5b83"></a>

### `get_voice_pan(voice_idx: int) → float`

[audio_effect_chorus.cpp, строка 255](../source/servers/0f16d7c454145c.html#f16)

Модификаторы `const`

Возвращает положение панорамирования для заданного `voice_idx`. Отрицательные значения означают левый канал, положительные — правый.

<a id="entry-0953e637316a2b"></a>

### `get_voice_rate_hz(voice_idx: int) → float`

[audio_effect_chorus.cpp, строка 207](../source/servers/0f16d7c454145c.html#f8)

Модификаторы `const`

Возвращает частоту низкочастотного осциллятора заданного параметра `voice_idx` в Гц.

<a id="entry-adc50ae8ac3260"></a>

### `set_voice_cutoff_hz(voice_idx: int, cutoff_hz: float) → void`

[audio_effect_chorus.cpp, строка 237](../source/servers/0f16d7c454145c.html#f13)

Устанавливает пороговое значение частоты низкочастотного фильтра для заданного параметра `voice_idx` в Гц. Частоты выше `cutoff_hz` удаляются из `voice_idx`. Значение может варьироваться от 1 до 20500.

<a id="entry-817548c2cb4c1d"></a>

### `set_voice_delay_ms(voice_idx: int, delay_ms: float) → void`

[audio_effect_chorus.cpp, строка 190](../source/servers/0f16d7c454145c.html#f5)

Устанавливает задержку заданного параметра `voice_idx` в миллисекундах по сравнению с исходным аудио. Значение может варьироваться от 0 до 50.

<a id="entry-a3ee5758449f37"></a>

### `set_voice_depth_ms(voice_idx: int, depth_ms: float) → void`

[audio_effect_chorus.cpp, строка 213](../source/servers/0f16d7c454145c.html#f9)

Задает глубину низкочастотного осциллятора заданного `voice_idx` в миллисекундах. Значение может варьироваться от 0 до 20.

<a id="entry-1ddb5465c776fe"></a>

### `set_voice_level_db(voice_idx: int, level_db: float) → void`

[audio_effect_chorus.cpp, строка 225](../source/servers/0f16d7c454145c.html#f11)

Устанавливает коэффициент усиления заданного параметра `voice_idx` в дБ. Значение может варьироваться от -60 до 24.

<a id="entry-6c5b374a389f2b"></a>

### `set_voice_pan(voice_idx: int, pan: float) → void`

[audio_effect_chorus.cpp, строка 249](../source/servers/0f16d7c454145c.html#f15)

Задает положение панорамирования для заданного параметра `voice_idx`. Отрицательные значения панорамируют звук влево, положительные — вправо. Значение может принимать значения от -1 до 1.

<a id="entry-4b4d9e0be6b8ee"></a>

### `set_voice_rate_hz(voice_idx: int, rate_hz: float) → void`

[audio_effect_chorus.cpp, строка 201](../source/servers/0f16d7c454145c.html#f7)

Задает частоту низкочастотного осциллятора заданного `voice_idx` в Гц. Значение может варьироваться от 0,1 до 20.

## Свойства

<a id="entry-e3fb2409cf6a06"></a>

### `dry`

Тип `float` · Запись `set_dry` · Чтение `get_dry` · По умолчанию `1.0`

Коэффициент громкости исходного аудио. Значение может варьироваться от 0 до 1.

<a id="entry-6b9596954c5d0b"></a>

### `voice/1/cutoff_hz`

Тип `float` · Запись `set_voice_cutoff_hz` · Чтение `get_voice_cutoff_hz` · По умолчанию `8000.0`

Пороговая частота низкочастотного фильтра голоса в Гц.

<a id="entry-107b99b086b48b"></a>

### `voice/1/delay_ms`

Тип `float` · Запись `set_voice_delay_ms` · Чтение `get_voice_delay_ms` · По умолчанию `15.0`

Задержка голоса в миллисекундах по сравнению с исходным аудиофайлом.

<a id="entry-6df5f4226e885b"></a>

### `voice/1/depth_ms`

Тип `float` · Запись `set_voice_depth_ms` · Чтение `get_voice_depth_ms` · По умолчанию `2.0`

Глубина низкочастотного осциллятора голоса в миллисекундах.

<a id="entry-4a4b0e84c634c4"></a>

### `voice/1/level_db`

Тип `float` · Запись `set_voice_level_db` · Чтение `get_voice_level_db` · По умолчанию `0.0`

Усиление голоса в дБ.

<a id="entry-c1beef162de32a"></a>

### `voice/1/pan`

Тип `float` · Запись `set_voice_pan` · Чтение `get_voice_pan` · По умолчанию `-0.5`

Позиция панорамирования голоса.

<a id="entry-190b7bf6dae2f5"></a>

### `voice/1/rate_hz`

Тип `float` · Запись `set_voice_rate_hz` · Чтение `get_voice_rate_hz` · По умолчанию `0.8`

Частота низкочастотного генератора голоса в Гц.

<a id="entry-5f57e00ff138cc"></a>

### `voice/2/cutoff_hz`

Тип `float` · Запись `set_voice_cutoff_hz` · Чтение `get_voice_cutoff_hz` · По умолчанию `8000.0`

Пороговая частота низкочастотного фильтра голоса в Гц.

<a id="entry-0501506a988520"></a>

### `voice/2/delay_ms`

Тип `float` · Запись `set_voice_delay_ms` · Чтение `get_voice_delay_ms` · По умолчанию `20.0`

Задержка голоса в миллисекундах по сравнению с исходным аудиофайлом.

<a id="entry-91e0060835aba6"></a>

### `voice/2/depth_ms`

Тип `float` · Запись `set_voice_depth_ms` · Чтение `get_voice_depth_ms` · По умолчанию `3.0`

Глубина низкочастотного осциллятора голоса в миллисекундах.

<a id="entry-0acb70f4e15861"></a>

### `voice/2/level_db`

Тип `float` · Запись `set_voice_level_db` · Чтение `get_voice_level_db` · По умолчанию `0.0`

Усиление голоса в дБ.

<a id="entry-8adb599b458675"></a>

### `voice/2/pan`

Тип `float` · Запись `set_voice_pan` · Чтение `get_voice_pan` · По умолчанию `0.5`

Позиция панорамирования голоса.

<a id="entry-390e4b569401e5"></a>

### `voice/2/rate_hz`

Тип `float` · Запись `set_voice_rate_hz` · Чтение `get_voice_rate_hz` · По умолчанию `1.2`

Частота низкочастотного генератора голоса в Гц.

<a id="entry-6a1b3f32e8405b"></a>

### `voice/3/cutoff_hz`

Тип `float` · Запись `set_voice_cutoff_hz` · Чтение `get_voice_cutoff_hz`

Пороговая частота низкочастотного фильтра голоса в Гц.

<a id="entry-be645f02375cc0"></a>

### `voice/3/delay_ms`

Тип `float` · Запись `set_voice_delay_ms` · Чтение `get_voice_delay_ms`

Задержка голоса в миллисекундах по сравнению с исходным аудиофайлом.

<a id="entry-3031ece80f63a7"></a>

### `voice/3/depth_ms`

Тип `float` · Запись `set_voice_depth_ms` · Чтение `get_voice_depth_ms`

Глубина низкочастотного осциллятора голоса в миллисекундах.

<a id="entry-a9b15ae434c092"></a>

### `voice/3/level_db`

Тип `float` · Запись `set_voice_level_db` · Чтение `get_voice_level_db`

Усиление голоса в дБ.

<a id="entry-520f7ffbbdf207"></a>

### `voice/3/pan`

Тип `float` · Запись `set_voice_pan` · Чтение `get_voice_pan`

Позиция панорамирования голоса.

<a id="entry-efcb75a1fb64e5"></a>

### `voice/3/rate_hz`

Тип `float` · Запись `set_voice_rate_hz` · Чтение `get_voice_rate_hz`

Частота низкочастотного генератора голоса в Гц.

<a id="entry-72fbbe7e9f2ac7"></a>

### `voice/4/cutoff_hz`

Тип `float` · Запись `set_voice_cutoff_hz` · Чтение `get_voice_cutoff_hz`

Пороговая частота низкочастотного фильтра голоса в Гц.

<a id="entry-3b654a05f66280"></a>

### `voice/4/delay_ms`

Тип `float` · Запись `set_voice_delay_ms` · Чтение `get_voice_delay_ms`

Задержка голоса в миллисекундах по сравнению с исходным аудиофайлом.

<a id="entry-b21e64d2bc0a98"></a>

### `voice/4/depth_ms`

Тип `float` · Запись `set_voice_depth_ms` · Чтение `get_voice_depth_ms`

Глубина низкочастотного осциллятора голоса в миллисекундах.

<a id="entry-393208a6005fa8"></a>

### `voice/4/level_db`

Тип `float` · Запись `set_voice_level_db` · Чтение `get_voice_level_db`

Усиление голоса в дБ.

<a id="entry-2408c694959430"></a>

### `voice/4/pan`

Тип `float` · Запись `set_voice_pan` · Чтение `get_voice_pan`

Позиция панорамирования голоса.

<a id="entry-6932190b5d744f"></a>

### `voice/4/rate_hz`

Тип `float` · Запись `set_voice_rate_hz` · Чтение `get_voice_rate_hz`

Частота низкочастотного генератора голоса в Гц.

<a id="entry-d189605be246fb"></a>

### `voice_count`

Тип `int` · Запись `set_voice_count` · Чтение `get_voice_count` · По умолчанию `2`

Количество голосов в эффекте. Значение может варьироваться от 1 до 4.

<a id="entry-8504a95c9499a6"></a>

### `wet`

Тип `float` · Запись `set_wet` · Чтение `get_wet` · По умолчанию `0.5`

Соотношение громкости всех голосов. Значение может варьироваться от 0 до 1.

## Дополнительные методы в дампе Windows

<a id="entry-b09d1b288690f1"></a>

### `set_voice_count(voices: int) → void`

[audio_effect_chorus.cpp, строка 181](../source/servers/0f16d7c454145c.html#f3)

Записывает значение свойства `voice_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fbe7d31264f15"></a>

### `get_voice_count() → int`

[audio_effect_chorus.cpp, строка 186](../source/servers/0f16d7c454145c.html#f4)

Возвращает значение свойства `voice_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4c9d1b5e7cc16d"></a>

### `set_wet(amount: float) → void`

[audio_effect_chorus.cpp, строка 261](../source/servers/0f16d7c454145c.html#f17)

Записывает значение свойства `wet`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94a55a60cd9a4c"></a>

### `get_wet() → float`

[audio_effect_chorus.cpp, строка 265](../source/servers/0f16d7c454145c.html#f18)

Возвращает значение свойства `wet`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c65f7518ed983e"></a>

### `set_dry(amount: float) → void`

[audio_effect_chorus.cpp, строка 269](../source/servers/0f16d7c454145c.html#f19)

Записывает значение свойства `dry`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6440786be0917e"></a>

### `get_dry() → float`

[audio_effect_chorus.cpp, строка 273](../source/servers/0f16d7c454145c.html#f20)

Возвращает значение свойства `dry`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/effects/audio_effect_chorus.cpp](../source/servers/0f16d7c454145c.html)
