# AudioStreamPlayer2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamPlayer2D.xml)

Воспроизводит позиционный звук в 2D-пространстве.

Воспроизводит звук, который ослабевает с расстоянием до слушателя.
По умолчанию звук слышен из центра экрана. Это можно изменить, добавив узел [AudioListener2D](type-AudioListener2D.md) к сцене и включив его, вызвав `AudioListener2D.make_current` для него.
См. также [AudioStreamPlayer](type-AudioStreamPlayer.md), чтобы воспроизвести звук непозиционно.
**Примечание:** Скрытие узла [AudioStreamPlayer2D](type-AudioStreamPlayer2D.md) не отключает его аудиовыход. Чтобы временно отключить аудиовыход [AudioStreamPlayer2D](type-AudioStreamPlayer2D.md), установите `volume_db` на очень низкое значение, например `-100` (которое не слышно человеческому слуху).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)

## Методы

<a id="entry-abdde94b6d6c8a"></a>

### `get_playback_position() → float`

[audio_stream_player_2d.cpp, строка 274](../source/scene/276c97e09b006e.html#f15)

Возвращает позицию в [AudioStream](type-AudioStream.md).

<a id="entry-58174d73dd7043"></a>

### `get_stream_playback() → AudioStreamPlayback`

[audio_stream_player_2d.cpp, строка 342](../source/scene/276c97e09b006e.html#f31)

Возвращает объект [AudioStreamPlayback](type-AudioStreamPlayback.md), связанный с этим [AudioStreamPlayer2D](type-AudioStreamPlayer2D.md).

<a id="entry-9b79433daca806"></a>

### `has_stream_playback() → bool`

[audio_stream_player_2d.cpp, строка 338](../source/scene/276c97e09b006e.html#f30)

Возвращает, может ли [AudioStreamPlayer](type-AudioStreamPlayer.md) вернуть объект [AudioStreamPlayback](type-AudioStreamPlayback.md) или нет.

<a id="entry-b38bc500d77aac"></a>

### `play(from_position: float = 0.0) → void`

[audio_stream_player_2d.cpp, строка 240](../source/scene/276c97e09b006e.html#f11)

Ставит звук в очередь для воспроизведения в следующем физическом кадре, начиная с указанной позиции `from_position` в секундах.

<a id="entry-473694249159b5"></a>

### `seek(to_position: float) → void`

[audio_stream_player_2d.cpp, строка 258](../source/scene/276c97e09b006e.html#f12)

Устанавливает позицию, с которой будет воспроизводиться звук, в секундах.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[audio_stream_player_2d.cpp, строка 262](../source/scene/276c97e09b006e.html#f13)

Остановка звука.

## Свойства

<a id="entry-8420c07d5311dc"></a>

### `area_mask`

Тип `int` · Запись `set_area_mask` · Чтение `get_area_mask` · По умолчанию `0`

Определяет, какие слои [Area2D](type-Area2D.md) влияют на звук для эффектов реверберации и аудиошины. Области можно использовать для перенаправления [AudioStream](type-AudioStream.md)s так, чтобы они воспроизводились на определенной аудиошине. Примером того, как это можно использовать, является создание области «воды», чтобы звуки, воспроизводимые в воде, перенаправлялись через аудиошину, чтобы они звучали так, как будто они воспроизводятся под водой.

<a id="entry-517297be1b7a34"></a>

### `attenuation`

Тип `float` · Запись `set_attenuation` · Чтение `get_attenuation` · По умолчанию `1.0`

Громкость звука уменьшается с расстоянием, причем показатель степени равен этому показателю.

<a id="entry-252d85d2e17d38"></a>

### `autoplay`

Тип `bool` · Запись `set_autoplay` · Чтение `is_autoplay_enabled` · По умолчанию `false`

Если `true`, звук воспроизводится при добавлении в дерево сцен.

<a id="entry-c14e00b36e7c4d"></a>

### `bus`

Тип `StringName` · Запись `set_bus` · Чтение `get_bus` · По умолчанию `&"Master"`

Шина, на которой воспроизводится этот звук.
**Примечание:** При установке этого свойства имейте в виду, что проверка соответствия данного имени существующей шине не выполняется. Это связано с тем, что макеты аудиошин могут быть загружены после установки этого свойства. Если данное имя не может быть разрешено во время выполнения, оно вернется к `"Master"`.

<a id="entry-3ab7ca5fbb6970"></a>

### `max_distance`

Тип `float` · Запись `set_max_distance` · Чтение `get_max_distance` · По умолчанию `2000.0`

Максимальное расстояние при котором можно услышать аудио.

<a id="entry-2dd2ab13e8deca"></a>

### `max_polyphony`

Тип `int` · Запись `set_max_polyphony` · Чтение `get_max_polyphony` · По умолчанию `1`

Максимальное количество звуков, которые этот узел может воспроизводить одновременно. Воспроизведение дополнительных звуков после достижения этого значения приведет к отключению самых старых звуков.

<a id="entry-2381f892c0ee9e"></a>

### `panning_strength`

Тип `float` · Запись `set_panning_strength` · Чтение `get_panning_strength` · По умолчанию `1.0`

Масштабирует силу панорамирования для этого узла, умножая базу `ProjectSettings.audio/general/2d_panning_strength` на этот коэффициент. Более высокие значения будут панорамировать аудио слева направо более драматично, чем более низкие значения.

<a id="entry-adb4c7aad880bc"></a>

### `pitch_scale`

Тип `float` · Запись `set_pitch_scale` · Чтение `get_pitch_scale` · По умолчанию `1.0`

Высота тона и темп звука как множитель частоты дискретизации аудиосэмпла.

<a id="entry-e64823803e81da"></a>

### `playback_type`

Тип `int` · Запись `set_playback_type` · Чтение `get_playback_type` · Перечисление `AudioServer.PlaybackType` · По умолчанию `0`

Тип воспроизведения потокового проигрывателя. Если установлено значение, отличное от значения по умолчанию, будет принудительно выбран этот тип воспроизведения.

**experimental** 

<a id="entry-d61fbf3114407d"></a>

### `playing`

Тип `bool` · Запись `set_playing` · Чтение `is_playing` · По умолчанию `false`

Если `true`, звук воспроизводится или поставлен в очередь на воспроизведение (см. `play`).

<a id="entry-d0c513b7f747f2"></a>

### `stream`

Тип `AudioStream` · Запись `set_stream` · Чтение `get_stream`

Объект [AudioStream](type-AudioStream.md) для воспроизведения.

<a id="entry-2ac220c05c99a8"></a>

### `stream_paused`

Тип `bool` · Запись `set_stream_paused` · Чтение `get_stream_paused` · По умолчанию `false`

Если `true`, воспроизведение приостанавливается. Вы можете возобновить его, установив `stream_paused` на `false`.

<a id="entry-57ebb92a3fce0b"></a>

### `volume_db`

Тип `float` · Запись `set_volume_db` · Чтение `get_volume_db` · По умолчанию `0.0`

Базовая громкость до затухания, в децибелах.

<a id="entry-c7f99949e916b8"></a>

### `volume_linear`

Тип `float` · Запись `set_volume_linear` · Чтение `get_volume_linear`

Базовый объем до затухания, как линейное значение.
**Примечание:** Этот член изменяет `volume_db` для удобства. Возвращаемое значение эквивалентно результату `@GlobalScope.db_to_linear` для `volume_db`. Установка этого члена эквивалентна установке `volume_db` на результат `@GlobalScope.linear_to_db` для значения.

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Издается, когда прекращается воспроизведение звука.

## Дополнительные методы в дампе Windows

<a id="entry-50006328a7468a"></a>

### `set_stream(stream: AudioStream) → void`

[audio_stream_player_2d.cpp, строка 207](../source/scene/276c97e09b006e.html#f3)

Записывает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6297fd8f2b7ac1"></a>

### `get_stream() → AudioStream`

[audio_stream_player_2d.cpp, строка 211](../source/scene/276c97e09b006e.html#f4)

Возвращает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4728988a3ba621"></a>

### `set_volume_db(volume_db: float) → void`

[audio_stream_player_2d.cpp, строка 215](../source/scene/276c97e09b006e.html#f5)

Записывает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d17de52049e118"></a>

### `get_volume_db() → float`

[audio_stream_player_2d.cpp, строка 220](../source/scene/276c97e09b006e.html#f6)

Возвращает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4773081813f662"></a>

### `set_volume_linear(volume_linear: float) → void`

[audio_stream_player_2d.cpp, строка 224](../source/scene/276c97e09b006e.html#f7)

Записывает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37a23c08290df9"></a>

### `get_volume_linear() → float`

[audio_stream_player_2d.cpp, строка 228](../source/scene/276c97e09b006e.html#f8)

Возвращает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6c1c8de91387b5"></a>

### `set_pitch_scale(pitch_scale: float) → void`

[audio_stream_player_2d.cpp, строка 232](../source/scene/276c97e09b006e.html#f9)

Записывает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-445fee1a4294e6"></a>

### `get_pitch_scale() → float`

[audio_stream_player_2d.cpp, строка 236](../source/scene/276c97e09b006e.html#f10)

Возвращает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df647663b850bc"></a>

### `is_playing() → bool`

[audio_stream_player_2d.cpp, строка 267](../source/scene/276c97e09b006e.html#f14)

Возвращает значение свойства `playing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35e270200a3f1f"></a>

### `set_bus(bus: StringName) → void`

[audio_stream_player_2d.cpp, строка 281](../source/scene/276c97e09b006e.html#f16)

Записывает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3884075d9f79c4"></a>

### `get_bus() → StringName`

[audio_stream_player_2d.cpp, строка 285](../source/scene/276c97e09b006e.html#f17)

Возвращает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-213cb9fca58ad2"></a>

### `set_autoplay(enable: bool) → void`

[audio_stream_player_2d.cpp, строка 289](../source/scene/276c97e09b006e.html#f18)

Записывает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee489a7a0fe57e"></a>

### `is_autoplay_enabled() → bool`

[audio_stream_player_2d.cpp, строка 293](../source/scene/276c97e09b006e.html#f19)

Возвращает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d63274413dc068"></a>

### `set_playing(enable: bool) → void`

Записывает значение свойства `playing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e54cf8fd8e52f7"></a>

### `set_max_distance(pixels: float) → void`

[audio_stream_player_2d.cpp, строка 305](../source/scene/276c97e09b006e.html#f22)

Записывает значение свойства `max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f17d3cd70285d7"></a>

### `get_max_distance() → float`

[audio_stream_player_2d.cpp, строка 310](../source/scene/276c97e09b006e.html#f23)

Возвращает значение свойства `max_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a64ef399bb7c88"></a>

### `set_attenuation(curve: float) → void`

[audio_stream_player_2d.cpp, строка 314](../source/scene/276c97e09b006e.html#f24)

Записывает значение свойства `attenuation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a0167a4fe9f451"></a>

### `get_attenuation() → float`

[audio_stream_player_2d.cpp, строка 318](../source/scene/276c97e09b006e.html#f25)

Возвращает значение свойства `attenuation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d2a5f3ad29fc03"></a>

### `set_area_mask(mask: int) → void`

[audio_stream_player_2d.cpp, строка 322](../source/scene/276c97e09b006e.html#f26)

Записывает значение свойства `area_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59879bb1b6eae0"></a>

### `get_area_mask() → int`

[audio_stream_player_2d.cpp, строка 326](../source/scene/276c97e09b006e.html#f27)

Возвращает значение свойства `area_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-90b39c6e7dca78"></a>

### `set_stream_paused(pause: bool) → void`

[audio_stream_player_2d.cpp, строка 330](../source/scene/276c97e09b006e.html#f28)

Записывает значение свойства `stream_paused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-967c334de5fe36"></a>

### `get_stream_paused() → bool`

[audio_stream_player_2d.cpp, строка 334](../source/scene/276c97e09b006e.html#f29)

Возвращает значение свойства `stream_paused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-38f707e7122541"></a>

### `set_max_polyphony(max_polyphony: int) → void`

[audio_stream_player_2d.cpp, строка 346](../source/scene/276c97e09b006e.html#f32)

Записывает значение свойства `max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-872fff66008493"></a>

### `get_max_polyphony() → int`

[audio_stream_player_2d.cpp, строка 350](../source/scene/276c97e09b006e.html#f33)

Возвращает значение свойства `max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3bc90adfc10c5a"></a>

### `set_panning_strength(panning_strength: float) → void`

[audio_stream_player_2d.cpp, строка 354](../source/scene/276c97e09b006e.html#f34)

Записывает значение свойства `panning_strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bb8ff439875f9e"></a>

### `get_panning_strength() → float`

[audio_stream_player_2d.cpp, строка 359](../source/scene/276c97e09b006e.html#f35)

Возвращает значение свойства `panning_strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba29dab2444f9b"></a>

### `set_playback_type(playback_type: enum::AudioServer.PlaybackType) → void`

[audio_stream_player_2d.cpp, строка 367](../source/scene/276c97e09b006e.html#f37)

Записывает значение свойства `playback_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-09cf4af15ac9ac"></a>

### `get_playback_type() → enum::AudioServer.PlaybackType`

[audio_stream_player_2d.cpp, строка 363](../source/scene/276c97e09b006e.html#f36)

Возвращает значение свойства `playback_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/audio_stream_player_2d.compat.inc](../source/scene/2ebd53d4f4690f.html)
- [scene/2d/audio_stream_player_2d.cpp](../source/scene/276c97e09b006e.html)
- [scene/2d/audio_stream_player_2d.h](../source/scene/425ab30a63dbbf.html)
