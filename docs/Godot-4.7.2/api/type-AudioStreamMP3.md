# AudioStreamMP3

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/mp3/doc_classes/AudioStreamMP3.xml)

MP3 audio stream драйвер.

Драйвер аудиопотока MP3. См. `data`, если вы хотите загрузить файл MP3 во время выполнения. Дополнительную информацию можно найти в [ResourceImporterMP3](type-ResourceImporterMP3.md).
**Примечание:** Этот класс может опционально поддерживать устаревшие форматы MP1 и MP2 при условии, что движок скомпилирован с опцией SCons `minimp3_extra_formats=yes`. Эти дополнительные форматы не включены по умолчанию.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)
- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-7be994d1327393"></a>

### `load_from_buffer(stream_data: PackedByteArray) → AudioStreamMP3`

[audio_stream_mp3.cpp, строка 317](../source/modules/c47ea28c2cd9c2.html#f35)

Модификаторы `static`

Создает новый экземпляр [AudioStreamMP3](type-AudioStreamMP3.md) из указанного буфера. Буфер должен содержать данные MP3.

<a id="entry-85c49c097cb4e4"></a>

### `load_from_file(path: String) → AudioStreamMP3`

[audio_stream_mp3.cpp, строка 325](../source/modules/c47ea28c2cd9c2.html#f36)

Модификаторы `static`

Создает новый экземпляр [AudioStreamMP3](type-AudioStreamMP3.md) из указанного пути к файлу. Файл должен быть в формате MP3.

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

<a id="entry-279d896cf8389e"></a>

### `data`

Тип `PackedByteArray` · Запись `set_data` · Чтение `get_data` · По умолчанию `PackedByteArray()`

Содержит аудиоданные в байтах.
Вы можете загрузить файл без необходимости его предварительного импорта, используя фрагмент кода ниже. Имейте в виду, что этот фрагмент загружает весь файл в память и может быть неидеальным для огромных файлов (сотни мегабайт и более).



```gdscript
func load_mp3(path):
	var file = FileAccess.open(path, FileAccess.READ)
	var sound = AudioStreamMP3.new()
	sound.data = file.get_buffer(file.get_length())
	return sound
```




```csharp
public AudioStreamMP3 LoadMP3(string path)
{
	using var file = FileAccess.Open(path, FileAccess.ModeFlags.Read);
	var sound = new AudioStreamMP3();
	sound.Data = file.GetBuffer(file.GetLength());
	return sound;
}
```

<a id="entry-ace6e5dff057be"></a>

### `loop`

Тип `bool` · Запись `set_loop` · Чтение `has_loop` · По умолчанию `false`

Если `true`, воспроизведение потока возобновится с указанного значения `loop_offset` после достижения конца аудиодорожки или после достижения конца последнего такта в соответствии с величиной, указанной в `beat_count`. Полезно для фоновых звуков и музыки.

<a id="entry-73271929c54456"></a>

### `loop_offset`

Тип `float` · Запись `set_loop_offset` · Чтение `get_loop_offset` · По умолчанию `0.0`

Время в секундах, через которое начинается трансляция после зацикливания.

## Дополнительные методы в дампе Windows

<a id="entry-f96b2ec0d7f270"></a>

### `set_data(data: PackedByteArray) → void`

[audio_stream_mp3.cpp, строка 222](../source/modules/c47ea28c2cd9c2.html#f19)

Записывает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cb1fd778ebaafa"></a>

### `get_data() → PackedByteArray`

[audio_stream_mp3.cpp, строка 243](../source/modules/c47ea28c2cd9c2.html#f20)

Возвращает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fef7c8ce93d9f9"></a>

### `set_loop(enable: bool) → void`

[audio_stream_mp3.cpp, строка 247](../source/modules/c47ea28c2cd9c2.html#f21)

Записывает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e30f3d5a154846"></a>

### `has_loop() → bool`

[audio_stream_mp3.cpp, строка 251](../source/modules/c47ea28c2cd9c2.html#f22)

Возвращает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-88b7ad2bf60f1c"></a>

### `set_loop_offset(seconds: float) → void`

[audio_stream_mp3.cpp, строка 255](../source/modules/c47ea28c2cd9c2.html#f23)

Записывает значение свойства `loop_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c4a4eb4b2389c"></a>

### `get_loop_offset() → float`

[audio_stream_mp3.cpp, строка 259](../source/modules/c47ea28c2cd9c2.html#f24)

Возвращает значение свойства `loop_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f4bed7cbb62834"></a>

### `set_bpm(bpm: float) → void`

[audio_stream_mp3.cpp, строка 275](../source/modules/c47ea28c2cd9c2.html#f28)

Записывает значение свойства `bpm`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6839bbab55ff53"></a>

### `get_bpm() → float`

[audio_stream_mp3.cpp, строка 281](../source/modules/c47ea28c2cd9c2.html#f29)

Возвращает значение свойства `bpm`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-db108a58aa2608"></a>

### `set_beat_count(count: int) → void`

[audio_stream_mp3.cpp, строка 285](../source/modules/c47ea28c2cd9c2.html#f30)

Записывает значение свойства `beat_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a9baa224f944ab"></a>

### `get_beat_count() → int`

[audio_stream_mp3.cpp, строка 291](../source/modules/c47ea28c2cd9c2.html#f31)

Возвращает значение свойства `beat_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f2f41fabe43aad"></a>

### `set_bar_beats(count: int) → void`

[audio_stream_mp3.cpp, строка 295](../source/modules/c47ea28c2cd9c2.html#f32)

Записывает значение свойства `bar_beats`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a2c52df9e9821d"></a>

### `get_bar_beats() → int`

[audio_stream_mp3.cpp, строка 301](../source/modules/c47ea28c2cd9c2.html#f33)

Возвращает значение свойства `bar_beats`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/mp3/audio_stream_mp3.cpp](../source/modules/c47ea28c2cd9c2.html)
- [modules/mp3/audio_stream_mp3.h](../source/modules/e6071dcdabfc5d.html)
