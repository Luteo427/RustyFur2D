# AudioStream

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStream.xml)

Базовый класс для аудиопотоков.

Базовый класс для аудиопотоков. Аудиопотоки используются для воспроизведения звуковых эффектов и музыки и поддерживают форматы файлов WAV (через [AudioStreamWAV](type-AudioStreamWAV.md)), Ogg (через [AudioStreamOggVorbis](type-AudioStreamOggVorbis.md)) и MP3 (через [AudioStreamMP3](type-AudioStreamMP3.md)).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)
- [Audio Generator Demo](https://godotengine.org/asset-library/asset/2759)
- [Audio Microphone Record Demo](https://godotengine.org/asset-library/asset/2760)
- [Audio Spectrum Visualizer Demo](https://godotengine.org/asset-library/asset/2762)

## Методы

<a id="entry-e2c68330b86941"></a>

### `_get_bar_beats() → int`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть тактовые доли этого потока.

<a id="entry-b92cca5734726b"></a>

### `_get_beat_count() → int`

Модификаторы `virtual const`

Переопределяемый метод. Должен возвращать общее количество тактов этого аудиопотока. Используется движком для определения позиции каждого такта.
В идеале возвращаемое значение должно основываться на частоте дискретизации потока (например, `AudioStreamWAV.mix_rate`).

<a id="entry-765b0a11d82005"></a>

### `_get_bpm() → float`

Модификаторы `virtual const`

Переопределяемый метод. Должен возвращать темп этого аудиопотока в ударах в минуту (BPM). Используется движком для определения позиции каждого удара.
В идеале возвращаемое значение должно основываться на частоте дискретизации потока (например, `AudioStreamWAV.mix_rate`).

<a id="entry-00ac0e56f0d12a"></a>

### `_get_length() → float`

Модификаторы `virtual const`

Переопределите этот метод, чтобы настроить возвращаемое значение `get_length`. Должен возвращать длину этого аудиопотока в секундах.

<a id="entry-101f36c2678d64"></a>

### `_get_parameter_list() → Dictionary[]`

Модификаторы `virtual const`

Верните контролируемые параметры этого потока. Этот массив содержит словари с форматом описания информации о свойствах (см. `Object.get_property_list`). Кроме того, значение по умолчанию для этого параметра должно быть добавлено в каждый словарь в поле "default_value".

<a id="entry-8a32ea82b712dd"></a>

### `_get_stream_name() → String`

Модификаторы `virtual const`

Переопределите этот метод, чтобы настроить имя, назначенное этому аудиопотоку. Не используется движком.

<a id="entry-4775afcd04b3a9"></a>

### `_get_tags() → Dictionary`

Модификаторы `virtual const`

Переопределите этот метод, чтобы настроить теги для этого аудиопотока. Должен возвращать [Dictionary](type-Dictionary.md) строк с тегом в качестве ключа и его содержимым в качестве значения.
Обычно используемые теги включают `title`, `artist`, `album`, `tracknumber` и `date`.

<a id="entry-aa2c5654fee0ee"></a>

### `_has_loop() → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы он возвращал `true`, если этот поток имеет зацикленность.

<a id="entry-dc994a96d66942"></a>

### `_instantiate_playback() → AudioStreamPlayback`

Модификаторы `virtual required const`

Переопределите этот метод, чтобы настроить возвращаемое значение `instantiate_playback`. Должен возвращать новый [AudioStreamPlayback](type-AudioStreamPlayback.md), созданный при воспроизведении потока (например, [AudioStreamPlayer](type-AudioStreamPlayer.md)).

<a id="entry-15779511c7d397"></a>

### `_is_monophonic() → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы настроить возвращаемое значение `is_monophonic`. Должен возвращать `true`, если этот аудиопоток поддерживает только один канал.

<a id="entry-193a68763fe1fa"></a>

### `can_be_sampled() → bool`

[audio_stream.h, строка 212](../source/servers/947eec81f47540.html#f5)

Модификаторы `const`

Возвращает, если текущий [AudioStream](type-AudioStream.md) может быть использован в качестве образца. Только статические потоки могут быть сэмплированы.

**experimental** 

<a id="entry-74db10199af07c"></a>

### `generate_sample() → AudioSample`

[audio_stream.cpp, строка 326](../source/servers/e6f0ac593f0bd3.html#f38)

Модификаторы `const`

Генерирует [AudioSample](type-AudioSample.md) на основе текущего потока.

**experimental** 

<a id="entry-1ecba5f6c7be0f"></a>

### `get_length() → float`

[audio_stream.cpp, строка 253](../source/servers/e6f0ac593f0bd3.html#f26)

Модификаторы `const`

Возвращает длительность аудиопотока в секундах. Если этот поток является [AudioStreamRandomizer](type-AudioStreamRandomizer.md), возвращает длительность последнего воспроизведенного потока. Если длительность потока не определена (например, для [AudioStreamGenerator](type-AudioStreamGenerator.md) и [AudioStreamMicrophone](type-AudioStreamMicrophone.md)), возвращает `0.0`.

<a id="entry-13a2122f280780"></a>

### `instantiate_playback() → AudioStreamPlayback`

[audio_stream.cpp, строка 242](../source/servers/e6f0ac593f0bd3.html#f24)

Возвращает недавно созданный [AudioStreamPlayback](type-AudioStreamPlayback.md), предназначенный для воспроизведения этого аудиопотока. Полезно, когда вы хотите расширить `_instantiate_playback`, но вызвать `instantiate_playback` из внутреннего подресурса AudioStream. Пример этого можно найти в исходном коде для `AudioStreamRandomPitch::instantiate_playback`.

<a id="entry-c485a382142b36"></a>

### `is_meta_stream() → bool`

[audio_stream.h, строка 215](../source/servers/947eec81f47540.html#f6)

Модификаторы `const`

Возвращает `true`, если поток является набором других потоков, и `false` в противном случае.

<a id="entry-62ee9fd9ab7642"></a>

### `is_monophonic() → bool`

[audio_stream.cpp, строка 259](../source/servers/e6f0ac593f0bd3.html#f27)

Модификаторы `const`

Возвращает `true`, если этот аудиопоток поддерживает только один канал (*монофония (monophony)*), или `false`, если аудиопоток поддерживает два или более каналов (*полифония (polyphony)*).

## Сигналы

<a id="entry-caaa4ca3d874bd"></a>

### `parameter_list_changed()`

Сигнал, который будет подаваться для уведомления об изменении списка параметров.

## Реализация в исходниках

- [servers/audio/audio_stream.cpp](../source/servers/e6f0ac593f0bd3.html)
- [servers/audio/audio_stream.h](../source/servers/947eec81f47540.html)
