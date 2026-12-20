# AudioStreamWAV

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamWAV.xml)

Сохраняет аудиоданные, загруженные из WAV-файлов.

AudioStreamWAV хранит звуковые образцы, загруженные из файлов WAV. Для воспроизведения сохраненного звука используйте [AudioStreamPlayer](type-AudioStreamPlayer.md) (для непозиционного звука) или [AudioStreamPlayer2D](type-AudioStreamPlayer2D.md)/[AudioStreamPlayer3D](type-AudioStreamPlayer3D.md) (для позиционного звука). Звук может быть зациклен.
Этот класс также можно использовать для хранения динамически сгенерированных аудиоданных PCM. См. также [AudioStreamGenerator](type-AudioStreamGenerator.md) для процедурной генерации звука.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)
- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-5a9ac45e19d8cb"></a>

### `load_from_buffer(stream_data: PackedByteArray, options: Dictionary = {}) → AudioStreamWAV`

[audio_stream_wav.cpp, строка 659](../source/scene/c1f3a8cd7c070d.html#f36)

Модификаторы `static`

Создает новый экземпляр [AudioStreamWAV](type-AudioStreamWAV.md) из указанного буфера. Буфер должен содержать данные WAV.
Ключи и значения `options` соответствуют свойствам [ResourceImporterWAV](type-ResourceImporterWAV.md). Использование `options` идентично `AudioStreamWAV.load_from_file`.

<a id="entry-e858254d42f4f5"></a>

### `load_from_file(path: String, options: Dictionary = {}) → AudioStreamWAV`

[audio_stream_wav.cpp, строка 1203](../source/scene/c1f3a8cd7c070d.html#f37)

Модификаторы `static`

Создает новый экземпляр [AudioStreamWAV](type-AudioStreamWAV.md) из указанного пути к файлу. Файл должен быть в формате WAV.
Ключи и значения `options` соответствуют свойствам [ResourceImporterWAV](type-ResourceImporterWAV.md).
**Пример:** Загрузите первый перетащенный файл как WAV и воспроизведите его:


```
@onready var audio_player = $AudioStreamPlayer

func _ready():
	get_window().files_dropped.connect(_on_files_dropped)

func _on_files_dropped(files):
	if files[0].get_extension() == "wav":
		audio_player.stream = AudioStreamWAV.load_from_file(files[0], {
				"force/max_rate": true,
				"force/max_rate_hz": 11025
			})
		audio_player.play()
```

<a id="entry-91594e1512caa1"></a>

### `save_to_wav(path: String) → int`

[audio_stream_wav.cpp, строка 532](../source/scene/c1f3a8cd7c070d.html#f32)

Перечисление результата `Error`

Сохраняет AudioStreamWAV как файл WAV в `path`. Сэмплы с форматами IMA ADPCM или Quite OK Audio не могут быть сохранены.
**Примечание:** Расширение `.wav` автоматически добавляется к `path`, если оно отсутствует.

## Свойства

<a id="entry-279d896cf8389e"></a>

### `data`

Тип `PackedByteArray` · Запись `set_data` · Чтение `get_data` · По умолчанию `PackedByteArray()`

Содержит аудиоданные в байтах.
**Примечание:** Если `format` установлен на `FORMAT_8_BITS`, это свойство ожидает данные PCM со знаком 8 бит. Для преобразования из беззнаковых 8 бит PCM вычтите 128 из каждого байта.
**Примечание:** Если `format` установлен на `FORMAT_QOA`, это свойство ожидает данные из полного файла QOA.

<a id="entry-c74eb13e2c9539"></a>

### `format`

Тип `int` · Запись `set_format` · Чтение `get_format` · Перечисление `AudioStreamWAV.Format` · По умолчанию `0`

Аудиоформат.

<a id="entry-d2719b45c8bd1e"></a>

### `loop_begin`

Тип `int` · Запись `set_loop_begin` · Чтение `get_loop_begin` · По умолчанию `0`

Начальная точка цикла (в количестве сэмплов относительно начала потока).

<a id="entry-f1ab31fd1ef328"></a>

### `loop_end`

Тип `int` · Запись `set_loop_end` · Чтение `get_loop_end` · По умолчанию `0`

Конечная точка цикла (в количестве сэмплов относительно начала потока).

<a id="entry-814f2c14f2afa2"></a>

### `loop_mode`

Тип `int` · Запись `set_loop_mode` · Чтение `get_loop_mode` · Перечисление `AudioStreamWAV.LoopMode` · По умолчанию `0`

Режим цикла.

<a id="entry-116517456a8e57"></a>

### `mix_rate`

Тип `int` · Запись `set_mix_rate` · Чтение `get_mix_rate` · По умолчанию `44100`

Частота дискретизации для микширования этого звука. Более высокие значения требуют больше места для хранения, но приводят к лучшему качеству.
В играх обычно используются следующие частоты дискретизации: `11025`, `16000`, `22050`, `32000`, `44100` и `48000`.
Согласно [теореме дискретизации Найквиста-Шеннона](https://en.wikipedia.org/wiki/Nyquist%E2%80%93Shannon_sampling_theorem), для человеческого слуха нет никакой разницы в качестве при выходе за пределы 40 000 Гц (поскольку большинство людей могут слышать только до ~20 000 Гц, часто меньше). Если вы используете более низкие звуки, такие как голоса, можно использовать более низкие частоты дискретизации, такие как `32000` или `22050`, без потери качества.

<a id="entry-b80f48e0161419"></a>

### `stereo`

Тип `bool` · Запись `set_stereo` · Чтение `is_stereo` · По умолчанию `false`

Если `true`, звук стерео.

<a id="entry-d04f0e3aed6298"></a>

### `tags`

Тип `Dictionary` · Запись `set_tags` · Чтение `get_tags` · По умолчанию `{}`

Содержит пользовательские теги, если они найдены в данных WAV.
Обычно используемые теги включают `title`, `artist`, `album`, `tracknumber` и `date`, (`date` не имеет стандартного формата даты).
**Примечание:** Не все теги *гарантированно* присутствует в каждом файле, поэтому обязательно учитывайте ключи, которые не всегда существуют.
**Примечание:** В настоящее время поддерживаются только файлы WAV, использующие фрагмент `LIST` с идентификатором `INFO` для кодирования тегов.

## Константы и перечисления

<a id="entry-cb9c6d121fc27b"></a>

### `FORMAT_8_BITS`

Значение `0` · Перечисление `Format`

8-битный аудиокодек PCM.

<a id="entry-a10aba05965b43"></a>

### `FORMAT_16_BITS`

Значение `1` · Перечисление `Format`

16-битный аудиокодек PCM.

<a id="entry-347947aa698385"></a>

### `FORMAT_IMA_ADPCM`

Значение `2` · Перечисление `Format`

Аудио сжимается с потерями по методу IMA ADPCM.

<a id="entry-01696055258020"></a>

### `FORMAT_QOA`

Значение `3` · Перечисление `Format`

Аудио сжато с потерями как [Quite OK Audio](https://qoaformat.org/).

<a id="entry-1a1498d9876d0f"></a>

### `LOOP_DISABLED`

Значение `0` · Перечисление `LoopMode`

Звук не зацикливается.

<a id="entry-fc7b492ef920df"></a>

### `LOOP_FORWARD`

Значение `1` · Перечисление `LoopMode`

Аудио зацикливает данные между `loop_begin` и `loop_end`, воспроизводя только вперед.

<a id="entry-0a37659d9d4d1d"></a>

### `LOOP_PINGPONG`

Значение `2` · Перечисление `LoopMode`

Аудио циклически воспроизводит данные между `loop_begin` и `loop_end`, воспроизводя их вперед и назад.

<a id="entry-7241145e628b08"></a>

### `LOOP_BACKWARD`

Значение `3` · Перечисление `LoopMode`

Аудио зацикливает данные между `loop_begin` и `loop_end`, воспроизводя их только в обратном порядке.

## Дополнительные методы в дампе Windows

<a id="entry-f96b2ec0d7f270"></a>

### `set_data(data: PackedByteArray) → void`

[audio_stream_wav.cpp, строка 519](../source/scene/c1f3a8cd7c070d.html#f30)

Записывает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cb1fd778ebaafa"></a>

### `get_data() → PackedByteArray`

[audio_stream_wav.cpp, строка 528](../source/scene/c1f3a8cd7c070d.html#f31)

Возвращает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f22009173540a2"></a>

### `set_format(format: enum::AudioStreamWAV.Format) → void`

[audio_stream_wav.cpp, строка 432](../source/scene/c1f3a8cd7c070d.html#f14)

Записывает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5df66442d341ce"></a>

### `get_format() → enum::AudioStreamWAV.Format`

[audio_stream_wav.cpp, строка 436](../source/scene/c1f3a8cd7c070d.html#f15)

Возвращает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-443252d051d417"></a>

### `set_loop_mode(loop_mode: enum::AudioStreamWAV.LoopMode) → void`

[audio_stream_wav.cpp, строка 440](../source/scene/c1f3a8cd7c070d.html#f16)

Записывает значение свойства `loop_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9bb9ab127e47cf"></a>

### `get_loop_mode() → enum::AudioStreamWAV.LoopMode`

[audio_stream_wav.cpp, строка 444](../source/scene/c1f3a8cd7c070d.html#f17)

Возвращает значение свойства `loop_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0cf6ef26c22aaf"></a>

### `set_loop_begin(loop_begin: int) → void`

[audio_stream_wav.cpp, строка 448](../source/scene/c1f3a8cd7c070d.html#f18)

Записывает значение свойства `loop_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97cf7ab8642dd4"></a>

### `get_loop_begin() → int`

[audio_stream_wav.cpp, строка 452](../source/scene/c1f3a8cd7c070d.html#f19)

Возвращает значение свойства `loop_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-725da1eb29b2af"></a>

### `set_loop_end(loop_end: int) → void`

[audio_stream_wav.cpp, строка 456](../source/scene/c1f3a8cd7c070d.html#f20)

Записывает значение свойства `loop_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b8de9e53a1af8"></a>

### `get_loop_end() → int`

[audio_stream_wav.cpp, строка 460](../source/scene/c1f3a8cd7c070d.html#f21)

Возвращает значение свойства `loop_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-68ba68b25942af"></a>

### `set_mix_rate(mix_rate: int) → void`

[audio_stream_wav.cpp, строка 464](../source/scene/c1f3a8cd7c070d.html#f22)

Записывает значение свойства `mix_rate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-442dace3314d44"></a>

### `get_mix_rate() → int`

[audio_stream_wav.cpp, строка 469](../source/scene/c1f3a8cd7c070d.html#f23)

Возвращает значение свойства `mix_rate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8747d520697335"></a>

### `set_stereo(stereo: bool) → void`

[audio_stream_wav.cpp, строка 473](../source/scene/c1f3a8cd7c070d.html#f24)

Записывает значение свойства `stereo`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0c0a38a966960"></a>

### `is_stereo() → bool`

[audio_stream_wav.cpp, строка 477](../source/scene/c1f3a8cd7c070d.html#f25)

Возвращает значение свойства `stereo`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c1b1db719fd8c"></a>

### `set_tags(tags: Dictionary) → void`

[audio_stream_wav.cpp, строка 481](../source/scene/c1f3a8cd7c070d.html#f26)

Записывает значение свойства `tags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a6a60e432e0cb"></a>

### `get_tags() → Dictionary`

[audio_stream_wav.cpp, строка 485](../source/scene/c1f3a8cd7c070d.html#f27)

Возвращает значение свойства `tags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/audio_stream_wav.cpp](../source/scene/c1f3a8cd7c070d.html)
- [scene/resources/audio_stream_wav.h](../source/scene/530857bbd653d7.html)
