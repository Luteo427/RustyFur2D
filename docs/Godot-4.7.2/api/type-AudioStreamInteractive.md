# AudioStreamInteractive

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/interactive_music/doc_classes/AudioStreamInteractive.xml)

Аудиопоток, который может воспроизводить музыку в интерактивном режиме, объединяя клипы и таблицу переходов.

Это аудиопоток, который может воспроизводить музыку интерактивно, объединяя клипы и таблицу переходов. Сначала необходимо добавить клипы, а затем правила перехода через `add_transition`. Кроме того, этот поток экспортирует параметр свойства для управления воспроизведением через [AudioStreamPlayer](type-AudioStreamPlayer.md), [AudioStreamPlayer2D](type-AudioStreamPlayer2D.md) или [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md).
Это используется путем заполнения ряда клипов, а затем настройки таблицы переходов. Оттуда клипы выбираются для воспроизведения, и музыка будет плавно переходить от текущего к новому, используя соответствующее правило перехода, определенное в таблице переходов.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)

## Методы

<a id="entry-0e193d530bd818"></a>

### `add_transition(from_clip: int, to_clip: int, from_time: int, to_time: int, fade_mode: int, fade_beats: float, use_filler_clip: bool = false, filler_clip: int = -1, hold_previous: bool = false) → void`

[audio_stream_interactive.cpp, строка 248](../source/modules/6747400e3058b6.html#f20)

Аргумент `from_time` · Перечисление `AudioStreamInteractive.TransitionFromTime`

Аргумент `to_time` · Перечисление `AudioStreamInteractive.TransitionToTime`

Аргумент `fade_mode` · Перечисление `AudioStreamInteractive.FadeMode`

Добавьте переход между двумя клипами. Укажите индексы исходного и конечного клипов или используйте константу `CLIP_ANY`, чтобы указать, что переход происходит из/в любой клип к этому.
* `from_time` указывает момент в текущем клипе, после срабатывания которого начнется переход.
* `to_time` указывает время в следующем клипе, с которого начнется воспроизведение.
* `fade_mode` указывает, как будет происходить затухание между клипами. Если вы не уверены, просто используйте `FADE_AUTOMATIC`, который использует наиболее распространенный тип затухания для каждой ситуации.
*`fade_beats` указывает, сколько ударов займет затухание. Разрешено использование десятичных дробей.
* `use_filler_clip` указывает, что между исходным и конечным клипами будет использоваться клип-заполнитель.
* `filler_clip` индекс клипа-заполнителя.
* Если используется `hold_previous`, то этот клип будет запомнен. Это можно использовать вместе с `AUTO_ADVANCE_RETURN_TO_HOLD`, чтобы вернуться к этому клипу после завершения воспроизведения другого.

<a id="entry-a7664f6f159333"></a>

### `erase_transition(from_clip: int, to_clip: int) → void`

[audio_stream_interactive.cpp, строка 230](../source/modules/6747400e3058b6.html#f18)

Удалите переход, указав индексы клипов `from_clip` и `to_clip`. `CLIP_ANY` можно использовать для любого из аргументов или для обоих.

<a id="entry-b0302621043a17"></a>

### `get_clip_auto_advance(clip_index: int) → int`

[audio_stream_interactive.cpp, строка 160](../source/modules/6747400e3058b6.html#f12)

Модификаторы `const`

Перечисление результата `AudioStreamInteractive.AutoAdvanceMode`

Возвращает, включено ли для клипа автоматическое продвижение. См. `set_clip_auto_advance`.

<a id="entry-71e9808eff33d8"></a>

### `get_clip_auto_advance_next_clip(clip_index: int) → int`

[audio_stream_interactive.cpp, строка 170](../source/modules/6747400e3058b6.html#f14)

Модификаторы `const`

Возвращает клип, к которому будет автоматически переходить клип, указанный в `clip_index`.

<a id="entry-8f4050951a2648"></a>

### `get_clip_name(clip_index: int) → StringName`

[audio_stream_interactive.cpp, строка 107](../source/modules/6747400e3058b6.html#f8)

Модификаторы `const`

Возвращает название клипа.

<a id="entry-5c2966d0ee61e2"></a>

### `get_clip_stream(clip_index: int) → AudioStream`

[audio_stream_interactive.cpp, строка 148](../source/modules/6747400e3058b6.html#f10)

Модификаторы `const`

Возвращает [AudioStream](type-AudioStream.md), связанный с клипом.

<a id="entry-baad1cff85507b"></a>

### `get_transition_fade_beats(from_clip: int, to_clip: int) → float`

[audio_stream_interactive.cpp, строка 289](../source/modules/6747400e3058b6.html#f24)

Модификаторы `const`

Возвращает время (в тактах) перехода (см. `add_transition`).

<a id="entry-a1f6aaaf42c30c"></a>

### `get_transition_fade_mode(from_clip: int, to_clip: int) → int`

[audio_stream_interactive.cpp, строка 283](../source/modules/6747400e3058b6.html#f23)

Модификаторы `const`

Перечисление результата `AudioStreamInteractive.FadeMode`

Возвращает режим перехода (см. `add_transition`).

<a id="entry-10b9ba6be88b28"></a>

### `get_transition_filler_clip(from_clip: int, to_clip: int) → int`

[audio_stream_interactive.cpp, строка 301](../source/modules/6747400e3058b6.html#f26)

Модификаторы `const`

Возвращает заполняющий клип для перехода (см. `add_transition`).

<a id="entry-6d905e38ea8f0b"></a>

### `get_transition_from_time(from_clip: int, to_clip: int) → int`

[audio_stream_interactive.cpp, строка 271](../source/modules/6747400e3058b6.html#f21)

Модификаторы `const`

Перечисление результата `AudioStreamInteractive.TransitionFromTime`

Верните исходную временную позицию для перехода (см. `add_transition`).

<a id="entry-d1bc2bd8e7fb12"></a>

### `get_transition_list() → PackedInt32Array`

[audio_stream_interactive.cpp, строка 238](../source/modules/6747400e3058b6.html#f19)

Модификаторы `const`

Вернуть список переходов (от, до чередующихся).

<a id="entry-edcb5be7bc68d0"></a>

### `get_transition_to_time(from_clip: int, to_clip: int) → int`

[audio_stream_interactive.cpp, строка 277](../source/modules/6747400e3058b6.html#f22)

Модификаторы `const`

Перечисление результата `AudioStreamInteractive.TransitionToTime`

Возвращает конечную временную позицию для перехода (см. `add_transition`).

<a id="entry-db13776c30c795"></a>

### `has_transition(from_clip: int, to_clip: int) → bool`

[audio_stream_interactive.cpp, строка 225](../source/modules/6747400e3058b6.html#f17)

Модификаторы `const`

Возвращает `true`, если указанный переход существует (был добавлен с помощью `add_transition`).

<a id="entry-b2406e29c5b2c2"></a>

### `is_transition_holding_previous(from_clip: int, to_clip: int) → bool`

[audio_stream_interactive.cpp, строка 307](../source/modules/6747400e3058b6.html#f27)

Модификаторы `const`

Возвращает, использует ли переход функциональность *удержания предыдущего (hold previous)* (см. `add_transition`).

<a id="entry-5eb62ac7470ded"></a>

### `is_transition_using_filler_clip(from_clip: int, to_clip: int) → bool`

[audio_stream_interactive.cpp, строка 295](../source/modules/6747400e3058b6.html#f25)

Модификаторы `const`

Возвращает, использует ли переход функциональность *заполнителя (filler clip)* (см. `add_transition`).

<a id="entry-7ae545b536d33d"></a>

### `set_clip_auto_advance(clip_index: int, mode: int) → void`

[audio_stream_interactive.cpp, строка 153](../source/modules/6747400e3058b6.html#f11)

Аргумент `mode` · Перечисление `AudioStreamInteractive.AutoAdvanceMode`

Укажите, будет ли клип автоматически перематываться, изменив режим автоматического перематывания.

<a id="entry-ec27305bbbc045"></a>

### `set_clip_auto_advance_next_clip(clip_index: int, auto_advance_next_clip: int) → void`

[audio_stream_interactive.cpp, строка 165](../source/modules/6747400e3058b6.html#f13)

Установите индекс следующего клипа, к которому этот клип будет автоматически переходить по завершении. Если воспроизводимый клип зацикливается, то автоматическое перемещение будет игнорироваться.

<a id="entry-f91e637b85f835"></a>

### `set_clip_name(clip_index: int, name: StringName) → void`

[audio_stream_interactive.cpp, строка 102](../source/modules/6747400e3058b6.html#f7)

Задайте название текущего клипа (для более легкой идентификации).

<a id="entry-c8ed743788dc3e"></a>

### `set_clip_stream(clip_index: int, stream: AudioStream) → void`

[audio_stream_interactive.cpp, строка 115](../source/modules/6747400e3058b6.html#f9)

Установите [AudioStream](type-AudioStream.md), связанный с текущим клипом.

## Свойства

<a id="entry-de8e3b21e213fc"></a>

### `clip_count`

Тип `int` · Запись `set_clip_count` · Чтение `get_clip_count` · По умолчанию `0`

Количество клипов, содержащихся в этом интерактивном плеере.

<a id="entry-8bd5fb83e4576f"></a>

### `initial_clip`

Тип `int` · Запись `set_initial_clip` · Чтение `get_initial_clip` · По умолчанию `0`

Индекс начального клипа, который будет воспроизведен первым при воспроизведении данного потока.

## Константы и перечисления

<a id="entry-469b9cc52687c2"></a>

### `TRANSITION_FROM_TIME_IMMEDIATE`

Значение `0` · Перечисление `TransitionFromTime`

Начните переход как можно скорее, не ждите какого-то определенного времени.

<a id="entry-b913632a8a30b1"></a>

### `TRANSITION_FROM_TIME_NEXT_BEAT`

Значение `1` · Перечисление `TransitionFromTime`

Переход, когда позиция воспроизведения клипа достигает следующего такта.

<a id="entry-0ad23f0cc13bfa"></a>

### `TRANSITION_FROM_TIME_NEXT_BAR`

Значение `2` · Перечисление `TransitionFromTime`

Переход, когда позиция воспроизведения клипа достигает следующего такта.

<a id="entry-a0a3e7e0de917b"></a>

### `TRANSITION_FROM_TIME_END`

Значение `3` · Перечисление `TransitionFromTime`

Переход после завершения воспроизведения текущего клипа.

<a id="entry-1dd121bcc78f95"></a>

### `TRANSITION_TO_TIME_SAME_POSITION`

Значение `0` · Перечисление `TransitionToTime`

Переход к той же позиции в клипе назначения. Это полезно, когда оба клипа имеют одинаковую длину и музыка должна плавно переходить между ними.

<a id="entry-680012797ef296"></a>

### `TRANSITION_TO_TIME_START`

Значение `1` · Перечисление `TransitionToTime`

Переход к началу целевого клипа.

<a id="entry-1c8870cd81daa6"></a>

### `TRANSITION_TO_TIME_PREVIOUS_POSITION`

Значение `2` · Перечисление `TransitionToTime`

Переход осуществляется к последней воспроизведенной позиции в целевом клипе, если ранее был переход из этого клипа. В противном случае воспроизведение начинается с начала целевого клипа.

<a id="entry-afa092b96dd4d9"></a>

### `FADE_DISABLED`

Значение `0` · Перечисление `FadeMode`

Не используйте затухание для перехода. Это полезно при переходе от конца клипа к началу клипа, и у каждого клипа есть свое начало/конец.

<a id="entry-b90ad7bb029f74"></a>

### `FADE_IN`

Значение `1` · Перечисление `FadeMode`

Используйте плавное появление следующего клипа, дайте текущему клипу закончиться.

<a id="entry-411544e0cb95aa"></a>

### `FADE_OUT`

Значение `2` · Перечисление `FadeMode`

Используйте затухание в текущем клипе, следующий клип начнется сам собой.

<a id="entry-c6c3e490a365d6"></a>

### `FADE_CROSS`

Значение `3` · Перечисление `FadeMode`

Используйте плавный переход между клипами.

<a id="entry-329eb29ebdff9a"></a>

### `FADE_AUTOMATIC`

Значение `4` · Перечисление `FadeMode`

Использовать автоматическую логику затухания в зависимости от перехода от/к. Рекомендуется использовать это по умолчанию.

<a id="entry-f3917658bacf45"></a>

### `AUTO_ADVANCE_DISABLED`

Значение `0` · Перечисление `AutoAdvanceMode`

Отключить автопереход (по умолчанию).

<a id="entry-fe345c07e6389a"></a>

### `AUTO_ADVANCE_ENABLED`

Значение `1` · Перечисление `AutoAdvanceMode`

Для включения автоматического перехода необходимо указать клип.

<a id="entry-b591cb93553e66"></a>

### `AUTO_ADVANCE_RETURN_TO_HOLD`

Значение `2` · Перечисление `AutoAdvanceMode`

Включить авто-переход, но вместо указания клипа воспроизведение вернется в режим паузы (см. `add_transition`).

<a id="entry-063550c2057008"></a>

### `CLIP_ANY`

Значение `-1`

Эта константа описывает, что любой клип действителен для определенного перехода как источник или как место назначения.

## Дополнительные методы в дампе Windows

<a id="entry-5d0fd79c1a06c1"></a>

### `set_clip_count(clip_count: int) → void`

[audio_stream_interactive.cpp, строка 51](../source/modules/6747400e3058b6.html#f3)

Записывает значение свойства `clip_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-756eccb35a2f99"></a>

### `get_clip_count() → int`

[audio_stream_interactive.cpp, строка 98](../source/modules/6747400e3058b6.html#f6)

Возвращает значение свойства `clip_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5286983606d82"></a>

### `set_initial_clip(clip_index: int) → void`

[audio_stream_interactive.cpp, строка 89](../source/modules/6747400e3058b6.html#f4)

Записывает значение свойства `initial_clip`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0455bd1578bc21"></a>

### `get_initial_clip() → int`

[audio_stream_interactive.cpp, строка 94](../source/modules/6747400e3058b6.html#f5)

Возвращает значение свойства `initial_clip`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/interactive_music/audio_stream_interactive.cpp](../source/modules/6747400e3058b6.html)
- [modules/interactive_music/audio_stream_interactive.h](../source/modules/c2604c53c77289.html)
