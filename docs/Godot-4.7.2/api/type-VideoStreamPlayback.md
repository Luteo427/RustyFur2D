# VideoStreamPlayback

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VideoStreamPlayback.xml)

Внутренний класс, используемый [VideoStream](type-VideoStream.md) для управления состоянием воспроизведения при воспроизведении из [VideoStreamPlayer](type-VideoStreamPlayer.md).

Этот класс предназначен для переопределения расширениями видеодекодера с пользовательскими реализациями [VideoStream](type-VideoStream.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-0d809869cf5ce4"></a>

### `_get_channels() → int`

Модификаторы `virtual const`

Возвращает количество аудиоканалов.

<a id="entry-00ac0e56f0d12a"></a>

### `_get_length() → float`

Модификаторы `virtual const`

Возвращает длительность видео в секундах, если она известна, или 0, если неизвестна.

<a id="entry-162a2de6b1f6f0"></a>

### `_get_mix_rate() → int`

Модификаторы `virtual const`

Возвращает частоту дискретизации звука, используемую для микширования.

<a id="entry-44a3f00bb4ad19"></a>

### `_get_playback_position() → float`

Модификаторы `virtual const`

Возвращает текущую временную метку воспроизведения. Вызывается в ответ на геттер `VideoStreamPlayer.stream_position`.

<a id="entry-c077e5a444dab4"></a>

### `_get_texture() → Texture2D`

Модификаторы `virtual const`

Выделяет [Texture2D](type-Texture2D.md), в котором будут отрисовываться декодированные видеокадры.

<a id="entry-902e7108a586bf"></a>

### `_is_paused() → bool`

Модификаторы `virtual const`

Возвращает приостановленный статус, установленный `_set_paused`.

<a id="entry-57f5fcaded0dae"></a>

### `_is_playing() → bool`

Модификаторы `virtual const`

Возвращает состояние воспроизведения, определенное вызовами `_play` и `_stop`.

<a id="entry-164743062647be"></a>

### `_play() → void`

Модификаторы `virtual`

Вызывается в ответ на `VideoStreamPlayer.autoplay` или `VideoStreamPlayer.play`. Обратите внимание, что ручное воспроизведение может также вызывать `_stop` несколько раз, прежде чем будет вызван этот метод. `_is_playing` должен возвращать `true` после воспроизведения.

<a id="entry-68fbb3782265fb"></a>

### `_seek(time: float) → void`

Модификаторы `virtual`

Ищет `time` секунд. Вызывается в ответ на сеттер `VideoStreamPlayer.stream_position`.

<a id="entry-7a2cc5e08fe755"></a>

### `_set_audio_track(idx: int) → void`

Модификаторы `virtual`

Выберите звуковую дорожку `idx`. Вызывается при начале воспроизведения и в ответ на сеттер `VideoStreamPlayer.audio_track`.

<a id="entry-5cc230bdcc8de3"></a>

### `_set_paused(paused: bool) → void`

Модификаторы `virtual`

Установите приостановленное состояние воспроизведения видео. `_is_paused` должен возвращать `paused`. Вызывается в ответ на сеттер `VideoStreamPlayer.paused`.

<a id="entry-0dd22f373f29f2"></a>

### `_stop() → void`

Модификаторы `virtual`

Останавливает воспроизведение. Может вызываться несколько раз перед `_play` или в ответ на `VideoStreamPlayer.stop`. `_is_playing` должен возвращать `false` после остановки.

<a id="entry-8b724384ca3549"></a>

### `_update(delta: float) → void`

Модификаторы `virtual required`

Отмечает воспроизведение видео на `delta` секунд. Вызывается каждый кадр, пока оба `_is_paused` и `_is_playing` возвращают `true`.

<a id="entry-581cdfe4e19906"></a>

### `mix_audio(num_frames: int, buffer: PackedFloat32Array = PackedFloat32Array(), offset: int = 0) → int`

[video_stream.cpp, строка 146](../source/scene/c3954f69677c51.html#f17)

Рендеринг `num_frames` аудиокадров (из `_get_channels` floats каждый) из `buffer`, начиная с индекса `offset` в массиве. Возвращает количество рендеринговых аудиокадров или -1 в случае ошибки.

## Реализация в исходниках

- [scene/resources/video_stream.cpp](../source/scene/c3954f69677c51.html)
