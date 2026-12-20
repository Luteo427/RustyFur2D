# AudioStreamPlayback

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamPlayback.xml)

Метакласс для воспроизведения звука.

Может воспроизводить, зацикливать, приостанавливать прокрутку аудио. См. [AudioStream](type-AudioStream.md) и [AudioStreamOggVorbis](type-AudioStreamOggVorbis.md) для использования.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio Generator Demo](https://godotengine.org/asset-library/asset/2759)

## Методы

<a id="entry-bd9d94145cd701"></a>

### `_get_loop_count() → int`

Модификаторы `virtual const`

Переопределяемый метод. Должен возвращать, сколько раз этот аудиопоток был зациклен. Большинство встроенных воспроизведений всегда возвращают `0`.

<a id="entry-1edff12ec23423"></a>

### `_get_parameter(name: StringName) → Variant`

Модификаторы `virtual const`

Возврат текущего значения параметра воспроизведения по имени (см. `AudioStream._get_parameter_list`).

<a id="entry-44a3f00bb4ad19"></a>

### `_get_playback_position() → float`

Модификаторы `virtual required const`

Переопределяемый метод. Должен возвращать текущий прогресс по аудиопотоку в секундах.

<a id="entry-57f5fcaded0dae"></a>

### `_is_playing() → bool`

Модификаторы `virtual required const`

Переопределяемый метод. Должен возвращать `true`, если это воспроизведение активно и воспроизводит свой аудиопоток.

<a id="entry-6181769cfddc4c"></a>

### `_mix(buffer: AudioFrame*, rate_scale: float, frames: int) → int`

Модификаторы `virtual required`

Переопределите этот метод, чтобы настроить способ микширования аудиопотока. Этот метод вызывается, даже если воспроизведение не активно.
**Примечание:** Не имеет смысла переопределять этот метод в GDScript или C#. Только GDExtension может воспользоваться им.

<a id="entry-904cf872d29529"></a>

### `_seek(position: float) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы настроить действия при поиске аудиопотока в указанной `position`, например, вызвав `AudioStreamPlayer.seek`.

<a id="entry-dbd2bbab5ebd4c"></a>

### `_set_parameter(name: StringName, value: Variant) → void`

Модификаторы `virtual`

Установить текущее значение параметра воспроизведения по имени (см. `AudioStream._get_parameter_list`).

<a id="entry-058c830eee4da9"></a>

### `_start(from_pos: float) → void`

Модификаторы `virtual required`

Переопределите этот метод, чтобы настроить то, что происходит при запуске воспроизведения в заданной позиции, например, вызвав `AudioStreamPlayer.play`.

<a id="entry-0dd22f373f29f2"></a>

### `_stop() → void`

Модификаторы `virtual required`

Переопределите этот метод, чтобы настроить действия, которые будут происходить при остановке воспроизведения, например, вызвав `AudioStreamPlayer.stop`.

<a id="entry-0196686e220103"></a>

### `_tag_used_streams() → void`

Модификаторы `virtual`

Переопределяемый метод. Вызывается всякий раз, когда аудиопоток микшируется, если воспроизведение активно и `AudioServer.set_enable_tagging_used_audio_streams` установлен в `true`. Плагины редактора могут использовать этот метод для «тегирования» текущей позиции вдоль аудиопотока и отображения ее в предварительном просмотре.

<a id="entry-ed376ed7b29c37"></a>

### `get_loop_count() → int`

[audio_stream.cpp, строка 48](../source/servers/e6f0ac593f0bd3.html#f3)

Модификаторы `const`

Возвращает количество зацикливаний потока.

<a id="entry-abdde94b6d6c8a"></a>

### `get_playback_position() → float`

[audio_stream.cpp, строка 54](../source/servers/e6f0ac593f0bd3.html#f4)

Модификаторы `const`

Возвращает текущую позицию в потоке в секундах.

<a id="entry-73e5def9f47cac"></a>

### `get_sample_playback() → AudioSamplePlayback`

[audio_stream.cpp, строка 119](../source/servers/e6f0ac593f0bd3.html#f15)

Модификаторы `const`

Возвращает [AudioSamplePlayback](type-AudioSamplePlayback.md), связанный с этим [AudioStreamPlayback](type-AudioStreamPlayback.md), для воспроизведения аудиосэмпла этого потока.

**experimental** 

<a id="entry-53ec4b3c5fe9c1"></a>

### `is_playing() → bool`

[audio_stream.cpp, строка 42](../source/servers/e6f0ac593f0bd3.html#f2)

Модификаторы `const`

Возвращает `true`, если поток воспроизводится.

<a id="entry-60e9eb0194dbab"></a>

### `mix_audio(rate_scale: float, frames: int) → PackedVector2Array`

[audio_stream.cpp, строка 83](../source/servers/e6f0ac593f0bd3.html#f8)

Смешивает до `frames` аудио из потока из текущей позиции со скоростью `rate_scale`, продвигая поток.
Возвращает [PackedVector2Array](type-PackedVector2Array.md), где каждый элемент содержит уровни громкости левого и правого каналов каждого кадра.
**Примечание:** Может возвращать меньше кадров, чем запрошено, обязательно используйте размер возвращаемого значения.

<a id="entry-3617936fe9c59e"></a>

### `seek(time: float = 0.0) → void`

[audio_stream.cpp, строка 59](../source/servers/e6f0ac593f0bd3.html#f5)

Ищет поток в указанное `time` в секундах.

<a id="entry-770ece33ec1b19"></a>

### `set_sample_playback(playback_sample: AudioSamplePlayback) → void`

[audio_stream.h, строка 114](../source/servers/947eec81f47540.html#f2)

Связывает [AudioSamplePlayback](type-AudioSamplePlayback.md) с этим [AudioStreamPlayback](type-AudioStreamPlayback.md) для воспроизведения аудиосэмпла этого потока.

**experimental** 

<a id="entry-6bb093e1e3f3d6"></a>

### `start(from_pos: float = 0.0) → void`

[audio_stream.cpp, строка 36](../source/servers/e6f0ac593f0bd3.html#f0)

Запускает поток с указанного `from_pos` в секундах.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[audio_stream.cpp, строка 39](../source/servers/e6f0ac593f0bd3.html#f1)

Останавливает поток.

## Реализация в исходниках

- [servers/audio/audio_stream.cpp](../source/servers/e6f0ac593f0bd3.html)
- [servers/audio/audio_stream.h](../source/servers/947eec81f47540.html)
