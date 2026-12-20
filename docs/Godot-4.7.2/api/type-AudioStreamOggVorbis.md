# AudioStreamOggVorbis

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/vorbis/doc_classes/AudioStreamOggVorbis.xml)

Класс, представляющий аудиопоток Ogg Vorbis.

Класс AudioStreamOggVorbis — это специализированный класс [AudioStream](type-AudioStream.md) для обработки файлов формата Ogg Vorbis. Он предоставляет функциональность для загрузки и воспроизведения файлов Ogg Vorbis, а также для управления зацикливанием и другими свойствами воспроизведения. Дополнительную информацию можно найти в [ResourceImporterOggVorbis](type-ResourceImporterOggVorbis.md).
Этот класс является частью системы аудиопотоков, которая также поддерживает файлы WAV через класс [AudioStreamWAV](type-AudioStreamWAV.md) и файлы MP3 через класс [AudioStreamMP3](type-AudioStreamMP3.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)
- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-324eae2715f4f7"></a>

### `load_from_buffer(stream_data: PackedByteArray) → AudioStreamOggVorbis`

[audio_stream_ogg_vorbis.cpp, строка 581](../source/modules/877d907ac7b2ec.html#f39)

Модификаторы `static`

Создает новый экземпляр [AudioStreamOggVorbis](type-AudioStreamOggVorbis.md) из указанного буфера. Буфер должен содержать данные Ogg Vorbis.

<a id="entry-72d1f5da519cb6"></a>

### `load_from_file(path: String) → AudioStreamOggVorbis`

[audio_stream_ogg_vorbis.cpp, строка 701](../source/modules/877d907ac7b2ec.html#f40)

Модификаторы `static`

Создает новый экземпляр [AudioStreamOggVorbis](type-AudioStreamOggVorbis.md) из указанного пути к файлу. Файл должен быть в формате Ogg Vorbis.

## Свойства

<a id="entry-d4e5c6e7b5e2dd"></a>

### `bar_beats`

Тип `int` · Запись `set_bar_beats` · Чтение `get_bar_beats` · По умолчанию `4`

Количество долей (ритм) в одном такте аудиодорожки.

<a id="entry-b393cb5c5105a1"></a>

### `beat_count`

Тип `int` · Запись `set_beat_count` · Чтение `get_beat_count` · По умолчанию `0`

Длительность аудиодорожки в тактах. Фактическая длительность аудиофайла может быть больше, чем указано в этом свойстве. Определяет конец аудио для зацикливания, [AudioStreamPlaylist](type-AudioStreamPlaylist.md) и [AudioStreamInteractive](type-AudioStreamInteractive.md).

<a id="entry-38290f8fdebe20"></a>

### `bpm`

Тип `float` · Запись `set_bpm` · Чтение `get_bpm` · По умолчанию `0.0`

Темп аудиодорожки, измеряемый в ударах в минуту.

<a id="entry-ace6e5dff057be"></a>

### `loop`

Тип `bool` · Запись `set_loop` · Чтение `has_loop` · По умолчанию `false`

Если `true`, воспроизведение потока возобновится с указанного значения `loop_offset` после достижения конца аудиодорожки или после достижения конца последнего такта в соответствии с величиной, указанной в `beat_count`. Полезно для фоновых звуков и музыки.

<a id="entry-73271929c54456"></a>

### `loop_offset`

Тип `float` · Запись `set_loop_offset` · Чтение `get_loop_offset` · По умолчанию `0.0`

Время в секундах, через которое начинается трансляция после зацикливания.

<a id="entry-79aef96a5e567c"></a>

### `packet_sequence`

Тип `OggPacketSequence` · Запись `set_packet_sequence` · Чтение `get_packet_sequence`

Содержит необработанные данные Ogg для этого потока.

<a id="entry-d04f0e3aed6298"></a>

### `tags`

Тип `Dictionary` · Запись `set_tags` · Чтение `get_tags` · По умолчанию `{}`

Содержит пользовательские теги, если они найдены в данных Ogg Vorbis.
Обычно используемые теги включают `title`, `artist`, `album`, `tracknumber` и `date`, (`date` не имеет стандартного формата даты).
**Примечание:** Не все теги *гарантированно* присутствует в каждом файле, поэтому обязательно учитывайте ключи, которые не всегда существуют.

## Дополнительные методы в дампе Windows

<a id="entry-541740552633c2"></a>

### `set_packet_sequence(packet_sequence: OggPacketSequence) → void`

[audio_stream_ogg_vorbis.cpp, строка 491](../source/modules/877d907ac7b2ec.html#f21)

Записывает значение свойства `packet_sequence`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-321e1d7a2f019d"></a>

### `get_packet_sequence() → OggPacketSequence`

[audio_stream_ogg_vorbis.cpp, строка 498](../source/modules/877d907ac7b2ec.html#f22)

Возвращает значение свойства `packet_sequence`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fef7c8ce93d9f9"></a>

### `set_loop(enable: bool) → void`

[audio_stream_ogg_vorbis.cpp, строка 502](../source/modules/877d907ac7b2ec.html#f23)

Записывает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e30f3d5a154846"></a>

### `has_loop() → bool`

[audio_stream_ogg_vorbis.cpp, строка 506](../source/modules/877d907ac7b2ec.html#f24)

Возвращает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-88b7ad2bf60f1c"></a>

### `set_loop_offset(seconds: float) → void`

[audio_stream_ogg_vorbis.cpp, строка 510](../source/modules/877d907ac7b2ec.html#f25)

Записывает значение свойства `loop_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c4a4eb4b2389c"></a>

### `get_loop_offset() → float`

[audio_stream_ogg_vorbis.cpp, строка 514](../source/modules/877d907ac7b2ec.html#f26)

Возвращает значение свойства `loop_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f4bed7cbb62834"></a>

### `set_bpm(bpm: float) → void`

[audio_stream_ogg_vorbis.cpp, строка 523](../source/modules/877d907ac7b2ec.html#f28)

Записывает значение свойства `bpm`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6839bbab55ff53"></a>

### `get_bpm() → float`

[audio_stream_ogg_vorbis.cpp, строка 529](../source/modules/877d907ac7b2ec.html#f29)

Возвращает значение свойства `bpm`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-db108a58aa2608"></a>

### `set_beat_count(count: int) → void`

[audio_stream_ogg_vorbis.cpp, строка 533](../source/modules/877d907ac7b2ec.html#f30)

Записывает значение свойства `beat_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a9baa224f944ab"></a>

### `get_beat_count() → int`

[audio_stream_ogg_vorbis.cpp, строка 539](../source/modules/877d907ac7b2ec.html#f31)

Возвращает значение свойства `beat_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f2f41fabe43aad"></a>

### `set_bar_beats(count: int) → void`

[audio_stream_ogg_vorbis.cpp, строка 543](../source/modules/877d907ac7b2ec.html#f32)

Записывает значение свойства `bar_beats`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a2c52df9e9821d"></a>

### `get_bar_beats() → int`

[audio_stream_ogg_vorbis.cpp, строка 549](../source/modules/877d907ac7b2ec.html#f33)

Возвращает значение свойства `bar_beats`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c1b1db719fd8c"></a>

### `set_tags(tags: Dictionary) → void`

[audio_stream_ogg_vorbis.cpp, строка 553](../source/modules/877d907ac7b2ec.html#f34)

Записывает значение свойства `tags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a6a60e432e0cb"></a>

### `get_tags() → Dictionary`

[audio_stream_ogg_vorbis.cpp, строка 557](../source/modules/877d907ac7b2ec.html#f35)

Возвращает значение свойства `tags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/vorbis/audio_stream_ogg_vorbis.cpp](../source/modules/877d907ac7b2ec.html)
- [modules/vorbis/audio_stream_ogg_vorbis.h](../source/modules/eaa339bdb34ea7.html)
