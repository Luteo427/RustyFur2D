# AudioStreamPlaybackResampled

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStreamPlayback](type-AudioStreamPlayback.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamPlaybackResampled.xml)

Класс воспроизведения, используемый для передискретизированных [AudioStream](type-AudioStream.md).

Класс Playback используется для микширования аудиосэмплов из [AudioStream](type-AudioStream.md) с помощью `AudioServer.get_mix_rate` с использованием кубической интерполяции.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-33b0a4618cdfd8"></a>

### `_get_stream_sampling_rate() → float`

Модификаторы `virtual required const`

Возвращает частоту дискретизации [AudioStream](type-AudioStream.md) в Гц. Используется для выполнения передискретизации.

<a id="entry-d8118126c67054"></a>

### `_mix_resampled(dst_buffer: AudioFrame*, frame_count: int) → int`

Модификаторы `virtual required`

Вызывается методом `begin_resample` для смешивания [AudioStream](type-AudioStream.md) с `AudioServer.get_mix_rate`. Использует `_get_stream_sampling_rate` в качестве частоты дискретизации источника. Возвращает количество смешанных кадров.

<a id="entry-cb504b5792ffdd"></a>

### `begin_resample() → void`

[audio_stream.cpp, строка 155](../source/servers/e6f0ac593f0bd3.html#f19)

Вызывается при воспроизведении [AudioStream](type-AudioStream.md). Очищает историю кубической интерполяции и начинает микширование, вызывая `_mix_resampled`.

## Реализация в исходниках

- [servers/audio/audio_stream.cpp](../source/servers/e6f0ac593f0bd3.html)
- [servers/audio/audio_stream.h](../source/servers/947eec81f47540.html)
