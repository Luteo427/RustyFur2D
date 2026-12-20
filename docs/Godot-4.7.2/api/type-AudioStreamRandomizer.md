# AudioStreamRandomizer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamRandomizer.xml)

Объединяет пул аудиопотоков с изменением высоты тона и громкости.

Выбирает случайный аудиопоток из пула в зависимости от режима воспроизведения и применяет случайное смещение высоты тона и громкости во время воспроизведения.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)

## Методы

<a id="entry-1ca7442e8651e1"></a>

### `add_stream(index: int, stream: AudioStream, weight: float = 1.0) → void`

[audio_stream.cpp, строка 491](../source/servers/e6f0ac593f0bd3.html#f56)

Вставить поток по указанному индексу. Если индекс меньше нуля, вставка происходит в конец базового пула.

<a id="entry-a122116b9e3ac1"></a>

### `get_stream(index: int) → AudioStream`

[audio_stream.cpp, строка 532](../source/servers/e6f0ac593f0bd3.html#f60)

Модификаторы `const`

Возвращает поток по указанному индексу.

<a id="entry-57ebb6fefdf0db"></a>

### `get_stream_probability_weight(index: int) → float`

[audio_stream.cpp, строка 543](../source/servers/e6f0ac593f0bd3.html#f62)

Модификаторы `const`

Возвращает вес вероятности, связанный с потоком по указанному индексу.

<a id="entry-23e80d13308947"></a>

### `move_stream(index_from: int, index_to: int) → void`

[audio_stream.cpp, строка 504](../source/servers/e6f0ac593f0bd3.html#f57)

Переместить поток из одного индекса в другой.

<a id="entry-028dd8cc2e89ab"></a>

### `remove_stream(index: int) → void`

[audio_stream.cpp, строка 519](../source/servers/e6f0ac593f0bd3.html#f58)

Удалить поток по указанному индексу.

<a id="entry-31e2421c46ea07"></a>

### `set_stream(index: int, stream: AudioStream) → void`

[audio_stream.cpp, строка 526](../source/servers/e6f0ac593f0bd3.html#f59)

Установите AudioStream по указанному индексу.

<a id="entry-cedeff8df020cf"></a>

### `set_stream_probability_weight(index: int, weight: float) → void`

[audio_stream.cpp, строка 537](../source/servers/e6f0ac593f0bd3.html#f61)

Установить вес вероятности потока по указанному индексу. Чем выше это значение, тем больше вероятность, что рандомизатор выберет этот поток во время случайных режимов воспроизведения.

## Свойства

<a id="entry-81860e916532d4"></a>

### `playback_mode`

Тип `int` · Запись `set_playback_mode` · Чтение `get_playback_mode` · Перечисление `AudioStreamRandomizer.PlaybackMode` · По умолчанию `0`

Управляет тем, как AudioStream Randomizer выбирает, какой AudioStream воспроизводить следующим.

<a id="entry-2b424514084bab"></a>

### `random_pitch`

Тип `float` · Запись `set_random_pitch` · Чтение `get_random_pitch` · По умолчанию `1.0`

Максимально возможный множитель частоты случайного изменения высоты тона. Высота тона будет выбрана случайным образом в диапазоне от `1.0 / random_pitch` до `random_pitch`. Значение `1.0` означает отсутствие изменения высоты тона. Значение `2.0` означает, что высота тона будет случайной, удвоенной или половинной.
**Примечание:** Установка этого свойства также устанавливает `random_pitch_semitones`.

<a id="entry-0e53198495616c"></a>

### `random_pitch_semitones`

Тип `float` · Запись `set_random_pitch_semitones` · Чтение `get_random_pitch_semitones` · По умолчанию `0.0`

Максимально возможное расстояние в полутонах для случайного изменения высоты тона. Значение `0.0` означает отсутствие изменения.
**Примечание:** Установка этого свойства также устанавливает `random_pitch`.

<a id="entry-016be9a4b46b00"></a>

### `random_volume_offset_db`

Тип `float` · Запись `set_random_volume_offset_db` · Чтение `get_random_volume_offset_db` · По умолчанию `0.0`

Интенсивность случайных колебаний громкости. Громкость будет увеличиваться или уменьшаться на случайное значение до `random_volume_offset_db`. Значение `0.0` означает отсутствие колебаний. Значение `3.0` означает, что громкость будет случайным образом изменяться в диапазоне от `-3.0 dB` до `+3.0 dB`.

<a id="entry-006e21a58dbda4"></a>

### `stream_{index}/stream`

Тип `AudioStream`

[AudioStream](type-AudioStream.md) по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. streams_count - 1`.

<a id="entry-813e8fb8568576"></a>

### `stream_{index}/weight`

Тип `float` · По умолчанию `1.0`

Вероятностный вес [AudioStream](type-AudioStream.md) по `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. streams_count - 1`.

<a id="entry-265cfcf5bfad5d"></a>

### `streams_count`

Тип `int` · Запись `set_streams_count` · Чтение `get_streams_count` · По умолчанию `0`

Количество потоков в пуле потоков.

## Константы и перечисления

<a id="entry-7893f4f70c9321"></a>

### `PLAYBACK_RANDOM_NO_REPEATS`

Значение `0` · Перечисление `PlaybackMode`

Выбирайте поток случайным образом в соответствии с весами вероятности, выбранными для каждого потока, но избегайте воспроизведения одного и того же потока дважды подряд, когда это возможно. Если в пуле присутствует только 1 звук, всегда будет воспроизводиться один и тот же звук, что фактически позволяет происходить повторам.

<a id="entry-2ab09e75101343"></a>

### `PLAYBACK_RANDOM`

Значение `1` · Перечисление `PlaybackMode`

Выберите поток случайным образом в соответствии с весами вероятности, выбранными для каждого потока. Если в пуле присутствует только 1 звук, всегда будет воспроизводиться один и тот же звук.

<a id="entry-8c556f0fe8ace6"></a>

### `PLAYBACK_SEQUENTIAL`

Значение `2` · Перечисление `PlaybackMode`

Воспроизведение потоков в том порядке, в котором они появляются в пуле потоков. Если в пуле присутствует только 1 звук, всегда будет воспроизводиться один и тот же звук.

## Дополнительные методы в дампе Windows

<a id="entry-3e87b24cd0e133"></a>

### `set_streams_count(count: int) → void`

[audio_stream.cpp, строка 548](../source/servers/e6f0ac593f0bd3.html#f63)

Записывает значение свойства `streams_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-02fc7fcd25ac07"></a>

### `get_streams_count() → int`

[audio_stream.cpp, строка 552](../source/servers/e6f0ac593f0bd3.html#f64)

Возвращает значение свойства `streams_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-075aef237d113e"></a>

### `set_random_pitch(scale: float) → void`

[audio_stream.cpp, строка 556](../source/servers/e6f0ac593f0bd3.html#f65)

Записывает значение свойства `random_pitch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-978e64ea7084ff"></a>

### `get_random_pitch() → float`

[audio_stream.cpp, строка 563](../source/servers/e6f0ac593f0bd3.html#f66)

Возвращает значение свойства `random_pitch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fdb927dff82960"></a>

### `set_random_pitch_semitones(semitones: float) → void`

[audio_stream.cpp, строка 567](../source/servers/e6f0ac593f0bd3.html#f67)

Записывает значение свойства `random_pitch_semitones`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d8eb4b6734a659"></a>

### `get_random_pitch_semitones() → float`

[audio_stream.cpp, строка 571](../source/servers/e6f0ac593f0bd3.html#f68)

Возвращает значение свойства `random_pitch_semitones`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1fb3b4a8194fc"></a>

### `set_random_volume_offset_db(db_offset: float) → void`

[audio_stream.cpp, строка 575](../source/servers/e6f0ac593f0bd3.html#f69)

Записывает значение свойства `random_volume_offset_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c037da8cd903c8"></a>

### `get_random_volume_offset_db() → float`

[audio_stream.cpp, строка 582](../source/servers/e6f0ac593f0bd3.html#f70)

Возвращает значение свойства `random_volume_offset_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7e631514e35f68"></a>

### `set_playback_mode(mode: enum::AudioStreamRandomizer.PlaybackMode) → void`

[audio_stream.cpp, строка 586](../source/servers/e6f0ac593f0bd3.html#f71)

Записывает значение свойства `playback_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a8c95135a47ca8"></a>

### `get_playback_mode() → enum::AudioStreamRandomizer.PlaybackMode`

[audio_stream.cpp, строка 590](../source/servers/e6f0ac593f0bd3.html#f72)

Возвращает значение свойства `playback_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/audio/audio_stream.cpp](../source/servers/e6f0ac593f0bd3.html)
- [servers/audio/audio_stream.h](../source/servers/947eec81f47540.html)
