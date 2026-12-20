# AudioStreamPlaybackPolyphonic

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStreamPlayback](type-AudioStreamPlayback.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamPlaybackPolyphonic.xml)

Экземпляр воспроизведения для [AudioStreamPolyphonic](type-AudioStreamPolyphonic.md).

Экземпляр воспроизведения для [AudioStreamPolyphonic](type-AudioStreamPolyphonic.md). После установки свойства `stream` для [AudioStreamPlayer](type-AudioStreamPlayer.md), [AudioStreamPlayer2D](type-AudioStreamPlayer2D.md) или [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md) экземпляр воспроизведения можно получить, вызвав методы `AudioStreamPlayer.get_stream_playback`, `AudioStreamPlayer2D.get_stream_playback` или `AudioStreamPlayer3D.get_stream_playback`.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-78972df2bb7857"></a>

### `is_stream_playing(stream: int) → bool`

[audio_stream_polyphonic.cpp, строка 319](../source/scene/100cb6d6386089.html#f20)

Модификаторы `const`

Возвращает `true`, если поток, связанный с данным целочисленным идентификатором, все еще воспроизводится. Проверьте `play_stream` для получения информации о том, когда этот идентификатор становится недействительным.

<a id="entry-170879cef0d291"></a>

### `play_stream(stream: AudioStream, from_offset: float = 0, volume_db: float = 0, pitch_scale: float = 1.0, playback_type: int = 0, bus: StringName = &"Master") → int`

[audio_stream_polyphonic.cpp, строка 212](../source/scene/100cb6d6386089.html#f15)

Аргумент `playback_type` · Перечисление `AudioServer.PlaybackType`

Воспроизвести [AudioStream](type-AudioStream.md) с заданным смещением, громкостью, высотой тона, типом воспроизведения и шиной. Воспроизведение начинается немедленно.
Возвращаемое значение — уникальный целочисленный идентификатор, связанный с этим потоком воспроизведения и который можно использовать для управления им.
Этот идентификатор становится недействительным, когда поток заканчивается (если он не зацикливается), когда останавливается [AudioStreamPlaybackPolyphonic](type-AudioStreamPlaybackPolyphonic.md) или когда вызывается `stop_stream`.
Эта функция возвращает `INVALID_ID`, если количество потоков, воспроизводимых в данный момент, равно `AudioStreamPolyphonic.polyphony`. Если вам требуется большее количество максимальной полифонии, увеличьте это значение.

<a id="entry-4602968f37bfd6"></a>

### `set_stream_pitch_scale(stream: int, pitch_scale: float) → void`

[audio_stream_polyphonic.cpp, строка 311](../source/scene/100cb6d6386089.html#f19)

Изменить масштаб тона потока. Аргумент `stream` — это целочисленный идентификатор, возвращаемый `play_stream`.

<a id="entry-44402fedb6b895"></a>

### `set_stream_volume(stream: int, volume_db: float) → void`

[audio_stream_polyphonic.cpp, строка 303](../source/scene/100cb6d6386089.html#f18)

Изменить громкость потока (в БД). Аргумент `stream` — это целочисленный идентификатор, возвращаемый `play_stream`.

<a id="entry-1efb39c449f4ae"></a>

### `stop_stream(stream: int) → void`

[audio_stream_polyphonic.cpp, строка 323](../source/scene/100cb6d6386089.html#f21)

Остановить поток. Аргумент `stream` — это целочисленный идентификатор, возвращаемый `play_stream`, который становится недействительным после вызова этой функции.

## Константы и перечисления

<a id="entry-89178f7e7a3332"></a>

### `INVALID_ID`

Значение `-1`

Возвращается `play_stream` в случае, если не удалось выделить поток для воспроизведения.

## Реализация в исходниках

- [scene/resources/audio_stream_polyphonic.compat.inc](../source/scene/f34212f0912368.html)
- [scene/resources/audio_stream_polyphonic.cpp](../source/scene/100cb6d6386089.html)
