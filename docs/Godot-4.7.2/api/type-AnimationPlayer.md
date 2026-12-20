# AnimationPlayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationMixer](type-AnimationMixer.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationPlayer.xml)

Узел, используемый для воспроизведения анимации.

Анимационный проигрыватель используется для воспроизведения анимаций общего назначения. Он содержит словарь ресурсов [AnimationLibrary](type-AnimationLibrary.md) и настраиваемые времена смешивания между анимационными переходами.
Некоторые методы и свойства используют один ключ для прямой ссылки на анимацию. Эти ключи форматируются как ключ для библиотеки, за которым следует косая черта, затем ключ для анимации в библиотеке, например `"movement/run"`. Если ключ библиотеки представляет собой пустую строку (известную как библиотека по умолчанию), косая черта опускается, являясь тем же ключом, который используется библиотекой.
[AnimationPlayer](type-AnimationPlayer.md) лучше подходит, чем [Tween](type-Tween.md), для более сложных анимаций, например, с нетривиальными временными интервалами. Его также можно использовать вместо [Tween](type-Tween.md), если редактор трека анимации удобнее, чем делать это в коде.
Обновление целевых свойств анимаций происходит в кадре процесса (process).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Sprite animation](../manual/tutorials/2d/2d_sprite_animation.html)
- [Animation documentation index](../manual/tutorials/animation/index.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-e9033c32ea621f"></a>

### `animation_get_next(animation_from: StringName) → StringName`

[animation_player.cpp, строка 837](../source/scene/8e8def668b2df7.html#f53)

Модификаторы `const`

Возвращает ключ анимации, которая ставится в очередь на воспроизведение после анимации `animation_from`.

<a id="entry-4b18a7352feb9d"></a>

### `animation_set_next(animation_from: StringName, animation_to: StringName) → void`

[animation_player.cpp, строка 832](../source/scene/8e8def668b2df7.html#f52)

Запускает анимацию `animation_to` после завершения анимации `animation_from`.

<a id="entry-212878068afcd4"></a>

### `clear_queue() → void`

[animation_player.cpp, строка 400](../source/scene/8e8def668b2df7.html#f13)

Очищает все поставленные в очередь невоспроизведенные анимации.

<a id="entry-a7185ac97d9755"></a>

### `get_blend_time(animation_from: StringName, animation_to: StringName) → float`

[animation_player.cpp, строка 868](../source/scene/8e8def668b2df7.html#f57)

Модификаторы `const`

Возвращает время смешивания (в секундах) между двумя анимациями, на которые ссылаются их ключи.

<a id="entry-18005c44cd94c9"></a>

### `get_method_call_mode() → int`

Модификаторы `const`

Перечисление результата `AnimationPlayer.AnimationMethodCallMode`

Возвращает режим вызова, используемый для треков "Call Method".

**deprecated** Вместо этого используйте `AnimationMixer.callback_mode_method`.

<a id="entry-e027de20c3ab88"></a>

### `get_playing_speed() → float`

[animation_player.cpp, строка 667](../source/scene/8e8def668b2df7.html#f32)

Модификаторы `const`

Возвращает фактическую скорость воспроизведения текущей анимации или `0`, если не воспроизводится. Эта скорость — свойство `speed_scale`, умноженное на аргумент `custom_speed`, указанный при вызове метода `play`.
Возвращает отрицательное значение, если текущая анимация воспроизводится в обратном направлении.

<a id="entry-bc8e53b27f29f1"></a>

### `get_process_callback() → int`

Модификаторы `const`

Перечисление результата `AnimationPlayer.AnimationProcessCallback`

Возвращает уведомление о процессе, в котором необходимо обновить анимацию.

**deprecated** Вместо этого используйте `AnimationMixer.callback_mode_process`.

<a id="entry-3f76e8783fa48b"></a>

### `get_queue() → StringName[]`

[animation_player.cpp, строка 391](../source/scene/8e8def668b2df7.html#f12)

Возвращает список ключей анимации, которые в данный момент находятся в очереди на воспроизведение.

<a id="entry-9557ec53644850"></a>

### `get_root() → NodePath`

Модификаторы `const`

Возвращает узел, из которого будут перемещаться ссылки на пути узлов.

**deprecated** Вместо этого используйте `AnimationMixer.root_node`.

<a id="entry-5cb8e044f989cf"></a>

### `get_section_end_time() → float`

[animation_player.cpp, строка 775](../source/scene/8e8def668b2df7.html#f44)

Модификаторы `const`

Возвращает время окончания воспроизводимого в данный момент раздела.

<a id="entry-1b79257c10aa4e"></a>

### `get_section_start_time() → float`

[animation_player.cpp, строка 770](../source/scene/8e8def668b2df7.html#f43)

Модификаторы `const`

Возвращает время начала раздела, воспроизводимого в данный момент.

<a id="entry-58f1cee9142906"></a>

### `has_section() → bool`

[animation_player.cpp, строка 780](../source/scene/8e8def668b2df7.html#f45)

Модификаторы `const`

Возвращает `true`, если в данный момент воспроизводится анимация с секцией.

<a id="entry-6f51df19f559da"></a>

### `is_animation_active() → bool`

Модификаторы `const`

Возвращает `true` Если анимация сейчас активна. Анимация активна, если она была проиграна с помощью метода `play` и еще не завершилась, или была остановлена с помощью метода `stop`.
Может быть использовано для проверки того что анимация на паузе или остановлена.


```
var is_paused = not is_playing() and is_animation_active()
var is_stopped = not is_playing() and not is_animation_active()
```

<a id="entry-53ec4b3c5fe9c1"></a>

### `is_playing() → bool`

[animation_player.cpp, строка 604](../source/scene/8e8def668b2df7.html#f23)

Модификаторы `const`

Возвращает `true`, если в данный момент воспроизводится анимация (даже если `speed_scale` и/или `custom_speed` равны `0`).

<a id="entry-2888aca4bc8319"></a>

### `pause() → void`

[animation_player.cpp, строка 651](../source/scene/8e8def668b2df7.html#f28)

Приостанавливает текущую воспроизводимую анимацию. `current_animation_position` будет сохранен, а вызов `play` или `play_backwards` без аргументов или с тем же именем анимации, что и `assigned_animation`, возобновит анимацию.
См. также `stop`.

<a id="entry-67db7ee5a9bb26"></a>

### `play(name: StringName = &"", custom_blend: float = -1, custom_speed: float = 1.0, from_end: bool = false) → void`

[animation_player.cpp, строка 416](../source/scene/8e8def668b2df7.html#f17)

Воспроизводит анимацию с ключом `name`. Можно задать пользовательское время смешивания и скорость.
Параметр `from_end` влияет только при переключении на новый трек анимации или на тот же трек, но в начале или конце. Он не влияет на возобновление воспроизведения, которое было приостановлено в середине анимации. Если `custom_speed` отрицательный, а `from_end` равен `true`, анимация будет воспроизводиться в обратном направлении (что эквивалентно вызову `play_backwards`).
[AnimationPlayer](type-AnimationPlayer.md) отслеживает свою текущую или последнюю воспроизведенную анимацию с помощью `assigned_animation`. Если этот метод вызывается с той же анимацией `name` или без параметра `name`, назначенная анимация возобновит воспроизведение, если она была приостановлена.
**Примечание:** Анимация будет обновлена при следующей обработке [AnimationPlayer](type-AnimationPlayer.md). Если другие переменные обновляются одновременно с этим вызовом, они могут обновиться слишком рано. Чтобы выполнить обновление немедленно, вызовите `advance(0)`.

<a id="entry-c01c30d0ae7430"></a>

### `play_backwards(name: StringName = &"", custom_blend: float = -1) → void`

[animation_player.cpp, строка 404](../source/scene/8e8def668b2df7.html#f14)

Воспроизводит анимацию с ключом `name` в обратном порядке.
Этот метод является сокращением для `play` с `custom_speed = -1.0` и `from_end = true`, поэтому см. его описание для получения дополнительной информации.

<a id="entry-721f247bb11a38"></a>

### `play_section(name: StringName = &"", start_time: float = -1, end_time: float = -1, custom_blend: float = -1, custom_speed: float = 1.0, from_end: bool = false) → void`

[animation_player.cpp, строка 459](../source/scene/8e8def668b2df7.html#f20)

Воспроизводит анимацию с ключом `name` и разделом, начинающимся с `start_time` и заканчивающимся на `end_time`. См. также `play`.
Установка `start_time` на значение вне диапазона анимации означает, что вместо этого будет использоваться начало анимации, а установка `end_time` на значение вне диапазона анимации означает, что вместо этого будет использоваться конец анимации. `start_time` не может быть равен `end_time`.

<a id="entry-100751dc7260f2"></a>

### `play_section_backwards(name: StringName = &"", start_time: float = -1, end_time: float = -1, custom_blend: float = -1) → void`

[animation_player.cpp, строка 412](../source/scene/8e8def668b2df7.html#f16)

Воспроизводит анимацию с ключом `name` и разделом, начинающимся с `start_time` и заканчивающимся на `end_time` в обратном порядке.
Этот метод является сокращением для `play_section` с `custom_speed = -1.0` и `from_end = true`, см. его описание для получения дополнительной информации.

<a id="entry-9d7130008a50be"></a>

### `play_section_with_markers(name: StringName = &"", start_marker: StringName = &"", end_marker: StringName = &"", custom_blend: float = -1, custom_speed: float = 1.0, from_end: bool = false) → void`

[animation_player.cpp, строка 428](../source/scene/8e8def668b2df7.html#f19)

Воспроизводит анимацию с ключом `name` и разделом, начинающимся с `start_marker` и заканчивающимся на `end_marker`.
Если начальный маркер пуст, раздел начинается с начала анимации. Если конечный маркер пуст, раздел заканчивается в конце анимации. См. также `play`.

<a id="entry-485e5bdce850f2"></a>

### `play_section_with_markers_backwards(name: StringName = &"", start_marker: StringName = &"", end_marker: StringName = &"", custom_blend: float = -1) → void`

[animation_player.cpp, строка 408](../source/scene/8e8def668b2df7.html#f15)

Воспроизводит анимацию с ключом `name` и разделом, начинающимся с `start_marker` и заканчивающимся на `end_marker` в обратном порядке.
Этот метод является сокращением для `play_section_with_markers` с `custom_speed = -1.0` и `from_end = true`, см. его описание для получения дополнительной информации.

<a id="entry-2cd782c500eb52"></a>

### `play_with_capture(name: StringName = &"", duration: float = -1.0, custom_blend: float = -1, custom_speed: float = 1.0, from_end: bool = false, trans_type: int = 0, ease_type: int = 0) → void`

[animation_player.cpp, строка 599](../source/scene/8e8def668b2df7.html#f22)

Аргумент `trans_type` · Перечисление `Tween.TransitionType`

Аргумент `ease_type` · Перечисление `Tween.EaseType`

См. также `AnimationMixer.capture`.
Вы можете использовать этот метод для использования более подробных параметров захвата, чем те, которые выполняются `playback_auto_capture`. Когда `playback_auto_capture` имеет значение `false`, этот метод почти такой же, как следующий:


```
capture(name, duration, trans_type, ease_type)
play(name, custom_blend, custom_speed, from_end)
```


Если `name` пусто, он указывает `assigned_animation`.
Если `duration` отрицательное значение, длительность устанавливается на интервал между текущей позицией и первым ключом, когда `from_end` равен `true`, вместо этого используется интервал между текущей позицией и последним ключом.
**Примечание:** `duration` учитывает `speed_scale`, но `custom_speed` — нет, поскольку кэш захвата интерполируется с результатом смешивания, и результат может содержать несколько анимаций.

<a id="entry-ed5bb1bfe4f54c"></a>

### `queue(name: StringName) → void`

[animation_player.cpp, строка 383](../source/scene/8e8def668b2df7.html#f11)

Ставит анимацию в очередь на воспроизведение после завершения текущей анимации и всех ранее поставленных в очередь анимаций.
**Примечание:** Если в данный момент воспроизводится зацикленная анимация, поставленная в очередь анимация никогда не будет воспроизведена, если только зацикленная анимация не будет каким-либо образом остановлена.

<a id="entry-5a873cce343442"></a>

### `reset_section() → void`

[animation_player.cpp, строка 765](../source/scene/8e8def668b2df7.html#f42)

Сбрасывает текущую секцию. Ничего не делает, если раздел не был установлен.

<a id="entry-ddd72748424d16"></a>

### `seek(seconds: float, update: bool = false, update_only: bool = false) → void`

[animation_player.cpp, строка 712](../source/scene/8e8def668b2df7.html#f34)

Ищет анимацию до момента времени `seconds` (в секундах). Если `update` равен `true`, анимация также обновляется, в противном случае она обновляется во время процесса. События между текущим кадром и `seconds` пропускаются.
Если `update_only` равен `true`, метод / аудио / дорожки воспроизведения анимации не будут обработаны.
**Примечание:** Поиск до конца анимации не выдает `AnimationMixer.animation_finished`. Если вы хотите пропустить анимацию и выдать сигнал, используйте `AnimationMixer.advance`.

<a id="entry-1784372b914513"></a>

### `set_blend_time(animation_from: StringName, animation_to: StringName, sec: float) → void`

[animation_player.cpp, строка 853](../source/scene/8e8def668b2df7.html#f56)

Указывает время смешивания (в секундах) между двумя анимациями, на которые ссылаются их ключи.

<a id="entry-d95fd3c863411f"></a>

### `set_method_call_mode(mode: int) → void`

Аргумент `mode` · Перечисление `AnimationPlayer.AnimationMethodCallMode`

Устанавливает режим вызова, используемый для треков "Call Method".

**deprecated** Вместо этого используйте `AnimationMixer.callback_mode_method`.

<a id="entry-61569bb870db4d"></a>

### `set_process_callback(mode: int) → void`

Аргумент `mode` · Перечисление `AnimationPlayer.AnimationProcessCallback`

Устанавливает уведомление о процессе, в котором необходимо обновить анимацию.

**deprecated** Вместо этого используйте `AnimationMixer.callback_mode_process`.

<a id="entry-ef1bf6a6c170c2"></a>

### `set_root(path: NodePath) → void`

Устанавливает узел, из которого будут перемещаться ссылки на пути узлов.

**deprecated** Вместо этого используйте `AnimationMixer.root_node`.

<a id="entry-f943a01e45134c"></a>

### `set_section(start_time: float = -1, end_time: float = -1) → void`

[animation_player.cpp, строка 757](../source/scene/8e8def668b2df7.html#f41)

Изменяет время начала и окончания воспроизводимого раздела. Текущая позиция воспроизведения будет зафиксирована в новом разделе. См. также `play_section`.

<a id="entry-dccff28944aa4a"></a>

### `set_section_with_markers(start_marker: StringName = &"", end_marker: StringName = &"") → void`

[animation_player.cpp, строка 741](../source/scene/8e8def668b2df7.html#f40)

Изменяет начальный и конечный маркеры воспроизводимого раздела. Текущая позиция воспроизведения будет зафиксирована в новом разделе. См. также `play_section_with_markers`.
Если аргумент пустой, раздел использует начало или конец анимации. Если оба пусты, это означает, что раздел не установлен.

<a id="entry-31ce2f1cdf2216"></a>

### `stop(keep_state: bool = false) → void`

[animation_player.cpp, строка 655](../source/scene/8e8def668b2df7.html#f29)

Останавливает текущую воспроизводимую анимацию. Позиция анимации сбрасывается на `0`, а `custom_speed` сбрасывается на `1.0`. См. также `pause`.
Если `keep_state` равен `true`, состояние анимации визуально не обновляется.
**Примечание:** Метод / аудио / дорожки воспроизведения анимации не будут обрабатываться этим методом.

## Свойства

<a id="entry-e945ecc7e3cc97"></a>

### `assigned_animation`

Тип `StringName` · Запись `set_assigned_animation` · Чтение `get_assigned_animation`

Если воспроизводится, ключ текущей анимации, в противном случае — последняя воспроизведенная анимация. Если установлено, это изменяет анимацию, но не воспроизводит ее, если она уже не воспроизводится. См. также `current_animation`.

<a id="entry-252d85d2e17d38"></a>

### `autoplay`

Тип `StringName` · Запись `set_autoplay` · Чтение `get_autoplay` · По умолчанию `&""`

Ключ анимации, воспроизводимой при загрузке сцены.

<a id="entry-bca307c9266ada"></a>

### `current_animation`

Тип `StringName` · Запись `set_current_animation` · Чтение `get_current_animation` · По умолчанию `&""`

Ключ текущей воспроизводимой анимации. Если анимация не воспроизводится, значением свойства является пустая строка. Изменение этого значения не перезапускает анимацию. См. `play` для получения дополнительной информации о воспроизведении анимаций.
**Примечание:** Хотя это свойство отображается в Инспекторе, оно не предназначено для редактирования и не сохраняется в сцене. Это свойство в основном используется для получения текущей воспроизводимой анимации и внутренне для дорожек воспроизведения анимации. Для получения дополнительной информации см. [Animation](type-Animation.md).

<a id="entry-24c8bc97e53341"></a>

### `current_animation_length`

Тип `float` · Чтение `get_current_animation_length`

Продолжительность (в секундах) текущей воспроизводимой анимации.

<a id="entry-f1823c824b2077"></a>

### `current_animation_position`

Тип `float` · Чтение `get_current_animation_position`

Позиция (в секундах) текущей воспроизводимой анимации.

<a id="entry-5a3145a268fd63"></a>

### `movie_quit_on_finish`

Тип `bool` · Запись `set_movie_quit_on_finish_enabled` · Чтение `is_movie_quit_on_finish_enabled` · По умолчанию `false`

Если `true` и движок работает в режиме Movie Maker (см. [MovieWriter](type-MovieWriter.md)), выходит из движка с помощью `SceneTree.quit`, как только анимация завершит воспроизведение в этом [AnimationPlayer](type-AnimationPlayer.md). Сообщение выводится, когда движок завершает работу по этой причине.
**Примечание:** Это подчиняется той же логике, что и сигнал `AnimationMixer.animation_finished`, поэтому он не выйдет из движка, если анимация установлена как циклическая.

<a id="entry-7a4caeba57f696"></a>

### `playback_auto_capture`

Тип `bool` · Запись `set_auto_capture` · Чтение `is_auto_capture` · По умолчанию `true`

Если `true`, выполняет `AnimationMixer.capture` перед воспроизведением автоматически. Это означает, что выполняется только `play_with_capture` с аргументами по умолчанию вместо `play`.
**Примечание:** Интерполяция захвата выполняется только в том случае, если анимация содержит трек захвата. См. также `Animation.UPDATE_CAPTURE`.

<a id="entry-7acc16c7a5d0e3"></a>

### `playback_auto_capture_duration`

Тип `float` · Запись `set_auto_capture_duration` · Чтение `get_auto_capture_duration` · По умолчанию `-1.0`

См. также `play_with_capture` и `AnimationMixer.capture`.
Если `playback_auto_capture_duration` имеет отрицательное значение, длительность устанавливается на интервал между текущей позицией и первым ключом.

<a id="entry-f762acc2f29ece"></a>

### `playback_auto_capture_ease_type`

Тип `int` · Запись `set_auto_capture_ease_type` · Чтение `get_auto_capture_ease_type` · Перечисление `Tween.EaseType` · По умолчанию `0`

Тип легкости интерполяции захвата. См. также `Tween.EaseType`.

<a id="entry-16991fa567f8d6"></a>

### `playback_auto_capture_transition_type`

Тип `int` · Запись `set_auto_capture_transition_type` · Чтение `get_auto_capture_transition_type` · Перечисление `Tween.TransitionType` · По умолчанию `0`

Тип перехода интерполяции захвата. См. также `Tween.TransitionType`.

<a id="entry-f7a9ef47065f83"></a>

### `playback_default_blend_time`

Тип `float` · Запись `set_default_blend_time` · Чтение `get_default_blend_time` · По умолчанию `0.0`

Время по умолчанию для смешивания анимаций. Диапазон от 0 до 4096 с точностью 0,01.

<a id="entry-bd1cdcec1afb3f"></a>

### `speed_scale`

Тип `float` · Запись `set_speed_scale` · Чтение `get_speed_scale` · По умолчанию `1.0`

Коэффициент масштабирования скорости. Например, если это значение равно `1`, то анимация воспроизводится с нормальной скоростью. Если это `0.5`, то она воспроизводится с половинной скоростью. Если это `2`, то она воспроизводится с двойной скоростью.
Если установлено отрицательное значение, анимация воспроизводится в обратном направлении. Если установлено значение `0`, анимация не будет продвигаться.

## Сигналы

<a id="entry-7bce994ec16772"></a>

### `animation_changed(old_name: StringName, new_name: StringName)`

Вызывается, когда анимация в очереди воспроизводится после завершения предыдущей анимации. См. также `AnimationPlayer.queue`.
**Примечание:** Сигнал не вызывается, когда анимация изменяется через `AnimationPlayer.play` или [AnimationTree](type-AnimationTree.md).

<a id="entry-55d32685a9dc85"></a>

### `current_animation_changed(anim_name: StringName)`

Вызывается при изменении `current_animation`.

## Константы и перечисления

<a id="entry-cb23c645509903"></a>

### `ANIMATION_PROCESS_PHYSICS`

Значение `0` · Перечисление `AnimationProcessCallback`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_PHYSICS`.

<a id="entry-7c33dffff19326"></a>

### `ANIMATION_PROCESS_IDLE`

Значение `1` · Перечисление `AnimationProcessCallback`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_IDLE`.

<a id="entry-456a2a41057b1d"></a>

### `ANIMATION_PROCESS_MANUAL`

Значение `2` · Перечисление `AnimationProcessCallback`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL`.

<a id="entry-87fadf87046dff"></a>

### `ANIMATION_METHOD_CALL_DEFERRED`

Значение `0` · Перечисление `AnimationMethodCallMode`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_METHOD_DEFERRED`.

<a id="entry-a46c39f4ea4283"></a>

### `ANIMATION_METHOD_CALL_IMMEDIATE`

Значение `1` · Перечисление `AnimationMethodCallMode`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_METHOD_IMMEDIATE`.

## Дополнительные методы в дампе Windows

<a id="entry-716f1a91864994"></a>

### `set_default_blend_time(sec: float) → void`

[animation_player.cpp, строка 845](../source/scene/8e8def668b2df7.html#f54)

Записывает значение свойства `playback_default_blend_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2e9f2ef4d179f3"></a>

### `get_default_blend_time() → float`

[animation_player.cpp, строка 849](../source/scene/8e8def668b2df7.html#f55)

Возвращает значение свойства `playback_default_blend_time`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b2bc372c9c35ae"></a>

### `set_auto_capture(auto_capture: bool) → void`

[animation_player.cpp, строка 880](../source/scene/8e8def668b2df7.html#f58)

Записывает значение свойства `playback_auto_capture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f1f750a864b1dc"></a>

### `is_auto_capture() → bool`

[animation_player.cpp, строка 885](../source/scene/8e8def668b2df7.html#f59)

Возвращает значение свойства `playback_auto_capture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e342a9b58c11a4"></a>

### `set_auto_capture_duration(auto_capture_duration: float) → void`

[animation_player.cpp, строка 889](../source/scene/8e8def668b2df7.html#f60)

Записывает значение свойства `playback_auto_capture_duration`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e2bea06ce9290c"></a>

### `get_auto_capture_duration() → float`

[animation_player.cpp, строка 893](../source/scene/8e8def668b2df7.html#f61)

Возвращает значение свойства `playback_auto_capture_duration`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb6bf472f1aadb"></a>

### `set_auto_capture_transition_type(auto_capture_transition_type: enum::Tween.TransitionType) → void`

[animation_player.cpp, строка 897](../source/scene/8e8def668b2df7.html#f62)

Записывает значение свойства `playback_auto_capture_transition_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea7fc801c2c6c8"></a>

### `get_auto_capture_transition_type() → enum::Tween.TransitionType`

[animation_player.cpp, строка 901](../source/scene/8e8def668b2df7.html#f63)

Возвращает значение свойства `playback_auto_capture_transition_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b624c02f459f0f"></a>

### `set_auto_capture_ease_type(auto_capture_ease_type: enum::Tween.EaseType) → void`

[animation_player.cpp, строка 905](../source/scene/8e8def668b2df7.html#f64)

Записывает значение свойства `playback_auto_capture_ease_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-84a46d559577c3"></a>

### `get_auto_capture_ease_type() → enum::Tween.EaseType`

[animation_player.cpp, строка 909](../source/scene/8e8def668b2df7.html#f65)

Возвращает значение свойства `playback_auto_capture_ease_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-54d02bd7c84ee3"></a>

### `set_current_animation(animation: StringName) → void`

[animation_player.cpp, строка 608](../source/scene/8e8def668b2df7.html#f24)

Записывает значение свойства `current_animation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92070cb0ecfd04"></a>

### `get_current_animation() → StringName`

[animation_player.cpp, строка 626](../source/scene/8e8def668b2df7.html#f25)

Возвращает значение свойства `current_animation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-089ff8538f7563"></a>

### `set_assigned_animation(animation: StringName) → void`

[animation_player.cpp, строка 630](../source/scene/8e8def668b2df7.html#f26)

Записывает значение свойства `assigned_animation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-566d25dcaefe21"></a>

### `get_assigned_animation() → StringName`

[animation_player.cpp, строка 647](../source/scene/8e8def668b2df7.html#f27)

Возвращает значение свойства `assigned_animation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-914ac77495f9e6"></a>

### `set_speed_scale(speed: float) → void`

[animation_player.cpp, строка 659](../source/scene/8e8def668b2df7.html#f30)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[animation_player.cpp, строка 663](../source/scene/8e8def668b2df7.html#f31)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b44069be080fac"></a>

### `set_autoplay(name: StringName) → void`

[animation_player.cpp, строка 784](../source/scene/8e8def668b2df7.html#f46)

Записывает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-060bd50d87356b"></a>

### `get_autoplay() → StringName`

[animation_player.cpp, строка 792](../source/scene/8e8def668b2df7.html#f47)

Возвращает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2a64c70da82c89"></a>

### `set_movie_quit_on_finish_enabled(enabled: bool) → void`

[animation_player.cpp, строка 796](../source/scene/8e8def668b2df7.html#f48)

Записывает значение свойства `movie_quit_on_finish`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e3a7f8103ac69"></a>

### `is_movie_quit_on_finish_enabled() → bool`

[animation_player.cpp, строка 800](../source/scene/8e8def668b2df7.html#f49)

Возвращает значение свойства `movie_quit_on_finish`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f674030aca70d2"></a>

### `get_current_animation_position() → float`

[animation_player.cpp, строка 731](../source/scene/8e8def668b2df7.html#f38)

Возвращает значение свойства `current_animation_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-62f50e8061ef81"></a>

### `get_current_animation_length() → float`

[animation_player.cpp, строка 736](../source/scene/8e8def668b2df7.html#f39)

Возвращает значение свойства `current_animation_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_player.compat.inc](../source/scene/2378672eddb94a.html)
- [scene/animation/animation_player.cpp](../source/scene/8e8def668b2df7.html)
