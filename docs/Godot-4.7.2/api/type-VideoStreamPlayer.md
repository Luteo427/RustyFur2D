# VideoStreamPlayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VideoStreamPlayer.xml)

Элемент управления, используемый для воспроизведения видео.

Элемент управления, используемый для воспроизведения ресурсов [VideoStream](type-VideoStream.md).
Поддерживаемые форматы видео: [Ogg Theora](https://www.theora.org/) (`.ogv`, [VideoStreamTheora](type-VideoStreamTheora.md)) и любой формат, предоставляемый через плагин GDExtension.
**Предупреждение:** В Интернете воспроизведение видео *будет* работать плохо из-за отсутствия архитектурно-специфических оптимизаций сборки.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Playing videos](../manual/tutorials/animation/playing_videos.html)

## Методы

<a id="entry-a2cc6bf7138d30"></a>

### `get_stream_length() → float`

[video_stream_player.cpp, строка 456](../source/scene/eb6aa07da0de2c.html#f30)

Модификаторы `const`

Продолжительность текущего потока в секундах.

<a id="entry-8a5494228474fd"></a>

### `get_stream_name() → String`

[video_stream_player.cpp, строка 449](../source/scene/eb6aa07da0de2c.html#f29)

Модификаторы `const`

Возвращает имя видеопотока или `"<No Stream>"`, если видеопоток не назначен.

<a id="entry-8fbd204badcb5b"></a>

### `get_video_texture() → Texture2D`

[video_stream_player.cpp, строка 478](../source/scene/eb6aa07da0de2c.html#f33)

Модификаторы `const`

Возвращает текущий кадр как [Texture2D](type-Texture2D.md).

<a id="entry-53ec4b3c5fe9c1"></a>

### `is_playing() → bool`

[video_stream_player.cpp, строка 362](../source/scene/eb6aa07da0de2c.html#f16)

Модификаторы `const`

Возвращает `true`, если видео воспроизводится.
**Примечание:** Видео все равно считается воспроизводимым, если оно приостановлено во время воспроизведения.

<a id="entry-bf90c9786b6b9f"></a>

### `play() → void`

[video_stream_player.cpp, строка 335](../source/scene/eb6aa07da0de2c.html#f14)

Начинает воспроизведение видео с начала. Если видео приостановлено, это не возобновит его воспроизведение.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[video_stream_player.cpp, строка 349](../source/scene/eb6aa07da0de2c.html#f15)

Останавливает воспроизведение видео и устанавливает позицию потока на 0.
**Примечание:** Хотя позиция потока будет установлена на 0, первый кадр видеопотока не станет текущим кадром.

## Свойства

<a id="entry-61fd79da9ceedf"></a>

### `audio_track`

Тип `int` · Запись `set_audio_track` · Чтение `get_audio_track` · По умолчанию `0`

Встроенная звуковая дорожка для воспроизведения.

<a id="entry-252d85d2e17d38"></a>

### `autoplay`

Тип `bool` · Запись `set_autoplay` · Чтение `has_autoplay` · По умолчанию `false`

Если `true`, воспроизведение начинается после загрузки сцены.

<a id="entry-a64a9967ecd86a"></a>

### `buffering_msec`

Тип `int` · Запись `set_buffering_msec` · Чтение `get_buffering_msec` · По умолчанию `500`

Количество времени в миллисекундах, которое необходимо сохранить в буфере во время воспроизведения.

<a id="entry-c14e00b36e7c4d"></a>

### `bus`

Тип `StringName` · Запись `set_bus` · Чтение `get_bus` · По умолчанию `&"Master"`

Аудиошина для воспроизведения звука.

<a id="entry-b8d63fe8c0014d"></a>

### `expand`

Тип `bool` · Запись `set_expand` · Чтение `has_expand` · По умолчанию `false`

Если `true`, видео масштабируется до размера элемента управления. В противном случае минимальный размер элемента управления будет автоматически скорректирован в соответствии с размерами видеопотока.

<a id="entry-ace6e5dff057be"></a>

### `loop`

Тип `bool` · Запись `set_loop` · Чтение `has_loop` · По умолчанию `false`

Если `true`, видео перезапускается по достижении конца.

<a id="entry-2ac2b8c94a0a5b"></a>

### `paused`

Тип `bool` · Запись `set_paused` · Чтение `is_paused` · По умолчанию `false`

Если `true`, видео приостанавливается.

<a id="entry-bd1cdcec1afb3f"></a>

### `speed_scale`

Тип `float` · Запись `set_speed_scale` · Чтение `get_speed_scale` · По умолчанию `1.0`

Текущая шкала скорости потока. `1.0` — это обычная скорость, `2.0` — это двойная скорость, а `0.5` — это половинная скорость. Шкала скорости `0.0` приостанавливает видео, аналогично установке `paused` на `true`.

<a id="entry-d0c513b7f747f2"></a>

### `stream`

Тип `VideoStream` · Запись `set_stream` · Чтение `get_stream`

Назначенный видеопоток. Смотрите описание поддерживаемых форматов.

<a id="entry-b1824ae9f7ec95"></a>

### `stream_position`

Тип `float` · Запись `set_stream_position` · Чтение `get_stream_position`

Текущее положение потока в секундах.

<a id="entry-6b4af733f321e6"></a>

### `volume`

Тип `float` · Запись `set_volume` · Чтение `get_volume`

Громкость звука как линейная величина.

<a id="entry-57ebb92a3fce0b"></a>

### `volume_db`

Тип `float` · Запись `set_volume_db` · Чтение `get_volume_db` · По умолчанию `0.0`

Громкость звука в дБ.

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Издается после завершения воспроизведения.

## Дополнительные методы в дампе Windows

<a id="entry-253567abb415e1"></a>

### `set_stream(stream: VideoStream) → void`

[video_stream_player.cpp, строка 266](../source/scene/eb6aa07da0de2c.html#f12)

Записывает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6056a5c00f605e"></a>

### `get_stream() → VideoStream`

[video_stream_player.cpp, строка 331](../source/scene/eb6aa07da0de2c.html#f13)

Возвращает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-61c6f8b17ab5a1"></a>

### `set_paused(paused: bool) → void`

[video_stream_player.cpp, строка 370](../source/scene/eb6aa07da0de2c.html#f17)

Записывает значение свойства `paused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c31cfc6b81ebaa"></a>

### `is_paused() → bool`

[video_stream_player.cpp, строка 390](../source/scene/eb6aa07da0de2c.html#f18)

Возвращает значение свойства `paused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf3621be6ea138"></a>

### `set_loop(loop: bool) → void`

[video_stream_player.cpp, строка 258](../source/scene/eb6aa07da0de2c.html#f10)

Записывает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e30f3d5a154846"></a>

### `has_loop() → bool`

[video_stream_player.cpp, строка 262](../source/scene/eb6aa07da0de2c.html#f11)

Возвращает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-292876da6cdcb1"></a>

### `set_volume(volume: float) → void`

[video_stream_player.cpp, строка 416](../source/scene/eb6aa07da0de2c.html#f23)

Записывает значение свойства `volume`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6a5016269dd22b"></a>

### `get_volume() → float`

[video_stream_player.cpp, строка 420](../source/scene/eb6aa07da0de2c.html#f24)

Возвращает значение свойства `volume`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f4aee0f0fb3f76"></a>

### `set_volume_db(db: float) → void`

[video_stream_player.cpp, строка 424](../source/scene/eb6aa07da0de2c.html#f25)

Записывает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d17de52049e118"></a>

### `get_volume_db() → float`

[video_stream_player.cpp, строка 432](../source/scene/eb6aa07da0de2c.html#f26)

Возвращает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-51042c3e99cde6"></a>

### `set_speed_scale(speed_scale: float) → void`

[video_stream_player.cpp, строка 440](../source/scene/eb6aa07da0de2c.html#f27)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[video_stream_player.cpp, строка 445](../source/scene/eb6aa07da0de2c.html#f28)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e097a03bc73fc3"></a>

### `set_audio_track(track: int) → void`

[video_stream_player.cpp, строка 402](../source/scene/eb6aa07da0de2c.html#f21)

Записывает значение свойства `audio_track`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-707a4029f8bdc4"></a>

### `get_audio_track() → int`

[video_stream_player.cpp, строка 412](../source/scene/eb6aa07da0de2c.html#f22)

Возвращает значение свойства `audio_track`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2da3889fd1c52a"></a>

### `set_stream_position(position: float) → void`

[video_stream_player.cpp, строка 470](../source/scene/eb6aa07da0de2c.html#f32)

Записывает значение свойства `stream_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2261697ce7b9d"></a>

### `get_stream_position() → float`

[video_stream_player.cpp, строка 463](../source/scene/eb6aa07da0de2c.html#f31)

Возвращает значение свойства `stream_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-14edd13a8d3776"></a>

### `set_autoplay(enabled: bool) → void`

[video_stream_player.cpp, строка 486](../source/scene/eb6aa07da0de2c.html#f34)

Записывает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-25bea29505f409"></a>

### `has_autoplay() → bool`

[video_stream_player.cpp, строка 490](../source/scene/eb6aa07da0de2c.html#f35)

Возвращает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-018b8e43d39bf7"></a>

### `set_expand(enable: bool) → void`

[video_stream_player.cpp, строка 244](../source/scene/eb6aa07da0de2c.html#f8)

Записывает значение свойства `expand`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb5b1bbe1e4122"></a>

### `has_expand() → bool`

[video_stream_player.cpp, строка 254](../source/scene/eb6aa07da0de2c.html#f9)

Возвращает значение свойства `expand`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2322a87ef57367"></a>

### `set_buffering_msec(msec: int) → void`

[video_stream_player.cpp, строка 394](../source/scene/eb6aa07da0de2c.html#f19)

Записывает значение свойства `buffering_msec`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-baba89b77b905d"></a>

### `get_buffering_msec() → int`

[video_stream_player.cpp, строка 398](../source/scene/eb6aa07da0de2c.html#f20)

Возвращает значение свойства `buffering_msec`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35e270200a3f1f"></a>

### `set_bus(bus: StringName) → void`

[video_stream_player.cpp, строка 494](../source/scene/eb6aa07da0de2c.html#f36)

Записывает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3884075d9f79c4"></a>

### `get_bus() → StringName`

[video_stream_player.cpp, строка 501](../source/scene/eb6aa07da0de2c.html#f37)

Возвращает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/video_stream_player.cpp](../source/scene/eb6aa07da0de2c.html)
