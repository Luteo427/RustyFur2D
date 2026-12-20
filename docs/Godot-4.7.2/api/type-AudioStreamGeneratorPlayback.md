# AudioStreamGeneratorPlayback

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStreamPlaybackResampled](type-AudioStreamPlaybackResampled.md) → [AudioStreamPlayback](type-AudioStreamPlayback.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamGeneratorPlayback.xml)

Воспроизводит звук, созданный с помощью [AudioStreamGenerator](type-AudioStreamGenerator.md).

Этот класс предназначен для использования с [AudioStreamGenerator](type-AudioStreamGenerator.md) для воспроизведения сгенерированного звука в реальном времени.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Audio Generator Demo](https://godotengine.org/asset-library/asset/2759)
- [Godot 3.2 will get new audio features](https://godotengine.org/article/godot-32-will-get-new-audio-features)

## Методы

<a id="entry-d92aa2645c93b8"></a>

### `can_push_buffer(amount: int) → bool`

[audio_stream_generator.cpp, строка 126](../source/servers/9abdcfffab3b13.html#f13)

Модификаторы `const`

Возвращает `true`, если буфер размером `amount` можно поместить в буфер данных аудиосэмпла без его переполнения, в противном случае — `false`.

<a id="entry-47498ea48eaa17"></a>

### `clear_buffer() → void`

[audio_stream_generator.cpp, строка 165](../source/servers/9abdcfffab3b13.html#f17)

Очищает буфер данных аудиосэмпла.

<a id="entry-c6be87634e7e86"></a>

### `get_frames_available() → int`

[audio_stream_generator.cpp, строка 157](../source/servers/9abdcfffab3b13.html#f15)

Модификаторы `const`

Возвращает количество кадров, которые можно поместить в буфер данных аудиосэмпла без его переполнения. Если результат `0`, буфер заполнен.

<a id="entry-25838b352b3724"></a>

### `get_skips() → int`

[audio_stream_generator.cpp, строка 161](../source/servers/9abdcfffab3b13.html#f16)

Модификаторы `const`

Возвращает количество пропусков воспроизведения из-за опустошения буфера в данных аудиосэмпла. Это значение сбрасывается в начале воспроизведения.

<a id="entry-e9a9b4baafcea9"></a>

### `push_buffer(frames: PackedVector2Array) → bool`

[audio_stream_generator.cpp, строка 130](../source/servers/9abdcfffab3b13.html#f14)

Помещает несколько аудиокадров данных в буфер. Обычно это эффективнее, чем `push_frame` в C# и компилируемых языках через GDExtension, но `push_buffer` может быть *менее* эффективным в GDScript.

<a id="entry-abced46b58be97"></a>

### `push_frame(frame: Vector2) → bool`

[audio_stream_generator.cpp, строка 115](../source/servers/9abdcfffab3b13.html#f12)

Помещает один аудио-фрейм данных в буфер. Обычно это менее эффективно, чем `push_buffer` в C# и компилируемых языках через GDExtension, но `push_frame` может быть *более* эффективным в GDScript.

## Реализация в исходниках

- [servers/audio/effects/audio_stream_generator.cpp](../source/servers/9abdcfffab3b13.html)
