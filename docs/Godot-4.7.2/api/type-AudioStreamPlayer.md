# AudioStreamPlayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamPlayer.xml)

Узел для воспроизведения звука.

Узел [AudioStreamPlayer](type-AudioStreamPlayer.md) воспроизводит аудиопоток непозиционно. Он идеально подходит для пользовательских интерфейсов, меню или фоновой музыки.
Чтобы использовать этот узел, `stream` необходимо установить на допустимый ресурс [AudioStream](type-AudioStream.md). Также поддерживается воспроизведение более одного звука одновременно, см. `max_polyphony`.
Если вам нужно воспроизвести звук в определенной позиции, используйте вместо этого [AudioStreamPlayer2D](type-AudioStreamPlayer2D.md) или [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)
- [Audio Device Changer Demo](https://godotengine.org/asset-library/asset/2758)
- [Audio Generator Demo](https://godotengine.org/asset-library/asset/2759)
- [Audio Microphone Record Demo](https://godotengine.org/asset-library/asset/2760)
- [Audio Spectrum Visualizer Demo](https://godotengine.org/asset-library/asset/2762)

## Методы

<a id="entry-abdde94b6d6c8a"></a>

### `get_playback_position() → float`

[audio_stream_player.cpp, строка 140](../source/scene/eda6e924d00470.html#f18)

Возвращает позицию в [AudioStream](type-AudioStream.md) последнего звука в секундах. Возвращает `0.0`, если звуки не воспроизводятся.
**Примечание:** Позиция не всегда точна, так как [AudioServer](type-AudioServer.md) не микширует звук в каждом обработанном кадре. Чтобы получить более точные результаты, добавьте `AudioServer.get_time_since_last_mix` к возвращаемой позиции.
**Примечание:** Этот метод всегда возвращает `0.0`, если `stream` является [AudioStreamInteractive](type-AudioStreamInteractive.md), так как он может воспроизводить несколько клипов одновременно.

<a id="entry-58174d73dd7043"></a>

### `get_stream_playback() → AudioStreamPlayback`

[audio_stream_player.cpp, строка 228](../source/scene/eda6e924d00470.html#f31)

Возвращает последний [AudioStreamPlayback](type-AudioStreamPlayback.md) этого узла, обычно последний созданный `play`. Если звуки не воспроизводятся, этот метод завершается ошибкой и возвращает пустое воспроизведение.

<a id="entry-9b79433daca806"></a>

### `has_stream_playback() → bool`

[audio_stream_player.cpp, строка 224](../source/scene/eda6e924d00470.html#f30)

Возвращает `true`, если какой-либо звук активен, даже если `stream_paused` установлен в `true`. См. также `playing` и `get_stream_playback`.

<a id="entry-b38bc500d77aac"></a>

### `play(from_position: float = 0.0) → void`

[audio_stream_player.cpp, строка 109](../source/scene/eda6e924d00470.html#f14)

Воспроизводит звук с начала или с указанного `from_position` в секундах.

<a id="entry-473694249159b5"></a>

### `seek(to_position: float) → void`

[audio_stream_player.cpp, строка 128](../source/scene/eda6e924d00470.html#f15)

Перезапускает все звуки, которые должны быть воспроизведены с указанного `to_position`, в секундах. Ничего не делает, если звуки не воспроизводятся.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[audio_stream_player.cpp, строка 132](../source/scene/eda6e924d00470.html#f16)

Останавливает все звуки из этого узла.

## Свойства

<a id="entry-252d85d2e17d38"></a>

### `autoplay`

Тип `bool` · Запись `set_autoplay` · Чтение `is_autoplay_enabled` · По умолчанию `false`

Если `true`, этот узел вызывает `play` при входе в дерево.

<a id="entry-c14e00b36e7c4d"></a>

### `bus`

Тип `StringName` · Запись `set_bus` · Чтение `get_bus` · По умолчанию `&"Master"`

Имя целевой шины. Все звуки из этого узла будут воспроизводиться на этой шине.
**Примечание:** Во время выполнения, если шины с указанным именем не существует, все звуки будут возвращаться на `"Master"`. См. также `AudioServer.get_bus_name`.

<a id="entry-2dd2ab13e8deca"></a>

### `max_polyphony`

Тип `int` · Запись `set_max_polyphony` · Чтение `get_max_polyphony` · По умолчанию `1`

Максимальное количество звуков, которые этот узел может воспроизводить одновременно. Вызов `play` после достижения этого значения отсечет самые старые звуки.

<a id="entry-8bef25ecfe2458"></a>

### `mix_target`

Тип `int` · Запись `set_mix_target` · Чтение `get_mix_target` · Перечисление `AudioStreamPlayer.MixTarget` · По умолчанию `0`

Каналы микширования. Не оказывает никакого эффекта, если обнаружено два динамика или меньше (см. `AudioServer.SpeakerMode`).

<a id="entry-adb4c7aad880bc"></a>

### `pitch_scale`

Тип `float` · Запись `set_pitch_scale` · Чтение `get_pitch_scale` · По умолчанию `1.0`

Высота и темп аудио, как множитель частоты дискретизации `stream`. Значение `2.0` удваивает высоту аудио, а значение `0.5` уменьшает высоту вдвое.

<a id="entry-e64823803e81da"></a>

### `playback_type`

Тип `int` · Запись `set_playback_type` · Чтение `get_playback_type` · Перечисление `AudioServer.PlaybackType` · По умолчанию `0`

Тип воспроизведения потокового проигрывателя. Если установлено значение, отличное от значения по умолчанию, будет принудительно выбран этот тип воспроизведения.

**experimental** 

<a id="entry-d61fbf3114407d"></a>

### `playing`

Тип `bool` · Запись `set_playing` · Чтение `is_playing` · По умолчанию `false`

Если `true`, этот узел воспроизводит звуки. Установка этого свойства имеет тот же эффект, что и `play` и `stop`.

<a id="entry-d0c513b7f747f2"></a>

### `stream`

Тип `AudioStream` · Запись `set_stream` · Чтение `get_stream`

Ресурс [AudioStream](type-AudioStream.md) для воспроизведения. Установка этого свойства останавливает все воспроизводимые в данный момент звуки. Если оставить пустым, [AudioStreamPlayer](type-AudioStreamPlayer.md) не будет работать.

<a id="entry-2ac220c05c99a8"></a>

### `stream_paused`

Тип `bool` · Запись `set_stream_paused` · Чтение `get_stream_paused` · По умолчанию `false`

Если `true`, звуки приостанавливаются. Установка `stream_paused` в `false` возобновляет все звуки.
**Примечание:** Это свойство автоматически изменяется при выходе или входе в дерево, или этот узел приостанавливается (см. `Node.process_mode`).

<a id="entry-57ebb92a3fce0b"></a>

### `volume_db`

Тип `float` · Запись `set_volume_db` · Чтение `get_volume_db` · По умолчанию `0.0`

Громкость звука в децибелах. Это смещение громкости `stream`.
**Примечание:** Для преобразования между децибелами и линейной энергией (как это делают большинство ползунков громкости) используйте `volume_linear` или `@GlobalScope.db_to_linear` и `@GlobalScope.linear_to_db`.

<a id="entry-c7f99949e916b8"></a>

### `volume_linear`

Тип `float` · Запись `set_volume_linear` · Чтение `get_volume_linear`

Громкость звука, как линейное значение.
**Примечание:** Этот член изменяет `volume_db` для удобства. Возвращаемое значение эквивалентно результату `@GlobalScope.db_to_linear` для `volume_db`. Установка этого члена эквивалентна установке `volume_db` на результат `@GlobalScope.linear_to_db` для значения.

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Выдается, когда звук заканчивается без прерываний. Этот сигнал *не* выдается при вызове `stop` или при выходе из дерева во время воспроизведения звуков.

## Константы и перечисления

<a id="entry-b209c694498d96"></a>

### `MIX_TARGET_STEREO`

Значение `0` · Перечисление `MixTarget`

Звук будет воспроизводиться только на первом канале. Это значение по умолчанию.

<a id="entry-9e0d07cb714b48"></a>

### `MIX_TARGET_SURROUND`

Значение `1` · Перечисление `MixTarget`

Звук будет воспроизводиться на всех каналах объемного звучания.

<a id="entry-082b2cdf6bd1dd"></a>

### `MIX_TARGET_CENTER`

Значение `2` · Перечисление `MixTarget`

Звук будет воспроизводиться на втором канале, который обычно является центральным.

## Дополнительные методы в дампе Windows

<a id="entry-50006328a7468a"></a>

### `set_stream(stream: AudioStream) → void`

[audio_stream_player.cpp, строка 51](../source/scene/eda6e924d00470.html#f1)

Записывает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6297fd8f2b7ac1"></a>

### `get_stream() → AudioStream`

[audio_stream_player.cpp, строка 67](../source/scene/eda6e924d00470.html#f5)

Возвращает значение свойства `stream`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4728988a3ba621"></a>

### `set_volume_db(volume_db: float) → void`

[audio_stream_player.cpp, строка 71](../source/scene/eda6e924d00470.html#f6)

Записывает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d17de52049e118"></a>

### `get_volume_db() → float`

[audio_stream_player.cpp, строка 81](../source/scene/eda6e924d00470.html#f7)

Возвращает значение свойства `volume_db`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4773081813f662"></a>

### `set_volume_linear(volume_linear: float) → void`

[audio_stream_player.cpp, строка 85](../source/scene/eda6e924d00470.html#f8)

Записывает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37a23c08290df9"></a>

### `get_volume_linear() → float`

[audio_stream_player.cpp, строка 89](../source/scene/eda6e924d00470.html#f9)

Возвращает значение свойства `volume_linear`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6c1c8de91387b5"></a>

### `set_pitch_scale(pitch_scale: float) → void`

[audio_stream_player.cpp, строка 93](../source/scene/eda6e924d00470.html#f10)

Записывает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-445fee1a4294e6"></a>

### `get_pitch_scale() → float`

[audio_stream_player.cpp, строка 97](../source/scene/eda6e924d00470.html#f11)

Возвращает значение свойства `pitch_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df647663b850bc"></a>

### `is_playing() → bool`

[audio_stream_player.cpp, строка 136](../source/scene/eda6e924d00470.html#f17)

Возвращает значение свойства `playing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35e270200a3f1f"></a>

### `set_bus(bus: StringName) → void`

[audio_stream_player.cpp, строка 144](../source/scene/eda6e924d00470.html#f19)

Записывает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3884075d9f79c4"></a>

### `get_bus() → StringName`

[audio_stream_player.cpp, строка 151](../source/scene/eda6e924d00470.html#f20)

Возвращает значение свойства `bus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-213cb9fca58ad2"></a>

### `set_autoplay(enable: bool) → void`

[audio_stream_player.cpp, строка 155](../source/scene/eda6e924d00470.html#f21)

Записывает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee489a7a0fe57e"></a>

### `is_autoplay_enabled() → bool`

[audio_stream_player.cpp, строка 159](../source/scene/eda6e924d00470.html#f22)

Возвращает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8e5d8100f3fcdf"></a>

### `set_mix_target(mix_target: enum::AudioStreamPlayer.MixTarget) → void`

[audio_stream_player.cpp, строка 163](../source/scene/eda6e924d00470.html#f23)

Записывает значение свойства `mix_target`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4f7053a37ea91c"></a>

### `get_mix_target() → enum::AudioStreamPlayer.MixTarget`

[audio_stream_player.cpp, строка 167](../source/scene/eda6e924d00470.html#f24)

Возвращает значение свойства `mix_target`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d63274413dc068"></a>

### `set_playing(enable: bool) → void`

Записывает значение свойства `playing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-90b39c6e7dca78"></a>

### `set_stream_paused(pause: bool) → void`

[audio_stream_player.cpp, строка 175](../source/scene/eda6e924d00470.html#f26)

Записывает значение свойства `stream_paused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-967c334de5fe36"></a>

### `get_stream_paused() → bool`

[audio_stream_player.cpp, строка 179](../source/scene/eda6e924d00470.html#f27)

Возвращает значение свойства `stream_paused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-38f707e7122541"></a>

### `set_max_polyphony(max_polyphony: int) → void`

[audio_stream_player.cpp, строка 101](../source/scene/eda6e924d00470.html#f12)

Записывает значение свойства `max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-872fff66008493"></a>

### `get_max_polyphony() → int`

[audio_stream_player.cpp, строка 105](../source/scene/eda6e924d00470.html#f13)

Возвращает значение свойства `max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba29dab2444f9b"></a>

### `set_playback_type(playback_type: enum::AudioServer.PlaybackType) → void`

[audio_stream_player.cpp, строка 236](../source/scene/eda6e924d00470.html#f33)

Записывает значение свойства `playback_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-09cf4af15ac9ac"></a>

### `get_playback_type() → enum::AudioServer.PlaybackType`

[audio_stream_player.cpp, строка 232](../source/scene/eda6e924d00470.html#f32)

Возвращает значение свойства `playback_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/audio/audio_stream_player.compat.inc](../source/scene/9e55774bce0c26.html)
- [scene/audio/audio_stream_player.cpp](../source/scene/eda6e924d00470.html)
