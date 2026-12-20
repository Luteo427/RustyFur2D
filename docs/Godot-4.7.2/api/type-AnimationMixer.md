# AnimationMixer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationMixer.xml)

Базовый класс для [AnimationPlayer](type-AnimationPlayer.md) и [AnimationTree](type-AnimationTree.md).

Базовый класс для [AnimationPlayer](type-AnimationPlayer.md) и [AnimationTree](type-AnimationTree.md) для управления списками анимации. Он также имеет общие свойства и методы для воспроизведения и смешивания.
После создания экземпляра данных информации о воспроизведении в расширенном классе, смешивание и обработка происходит в [AnimationMixer](type-AnimationMixer.md).

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Migrating Animations from Godot 4.0 to 4.3](https://godotengine.org/article/migrating-animations-from-godot-4-0-to-4-3/)

## Методы

<a id="entry-8049f6737eeb65"></a>

### `_post_process_key_value(animation: Animation, track: int, value: Variant, object_id: int, object_sub_idx: int) → Variant`

[animation_mixer.cpp, строка 1030](../source/scene/279ec15238dadf.html#f53)

Модификаторы `virtual const`

Виртуальная функция для обработки после получения ключа во время воспроизведения.

<a id="entry-b07f5ed352534e"></a>

### `add_animation_library(name: StringName, library: AnimationLibrary) → int`

[animation_mixer.cpp, строка 295](../source/scene/279ec15238dadf.html#f18)

Перечисление результата `Error`

Добавляет `library` в проигрыватель анимации под ключом `name`.
AnimationMixer имеет глобальную библиотеку по умолчанию с пустой строкой в качестве ключа. Для добавления анимации в глобальную библиотеку:



```gdscript
var global_library = mixer.get_animation_library("")
global_library.add_animation("animation_name", animation_resource)
```

<a id="entry-1eac839d40d981"></a>

### `advance(delta: float) → void`

[animation_mixer.cpp, строка 2112](../source/scene/279ec15238dadf.html#f66)

Вручную продвиньте анимацию на указанное время (в секундах).

<a id="entry-ecd5075074c92d"></a>

### `capture(name: StringName, duration: float, trans_type: int = 0, ease_type: int = 0) → void`

[animation_mixer.cpp, строка 2344](../source/scene/279ec15238dadf.html#f86)

Аргумент `trans_type` · Перечисление `Tween.TransitionType`

Аргумент `ease_type` · Перечисление `Tween.EaseType`

Если анимационная дорожка, указанная `name`, имеет опцию `Animation.UPDATE_CAPTURE`, сохраняет текущие значения объектов, указанных путем дорожки, как кэш. Если уже есть захваченный кэш, старый кэш отбрасывается.
После этого он будет интерполироваться с текущим результатом смешивания анимации во время процесса воспроизведения в течение времени, указанного `duration`, работая как кроссфейд.
Вы можете указать `trans_type` в качестве кривой для интерполяции. Для лучших результатов может быть целесообразно указать `Tween.TRANS_LINEAR` для случаев, когда первый ключ дорожки начинается с ненулевого значения или когда значение ключа не меняется, и `Tween.TRANS_QUAD` для случаев, когда значение ключа изменяется линейно.

<a id="entry-c2c5bdd551c8af"></a>

### `clear_caches() → void`

[animation_mixer.cpp, строка 2116](../source/scene/279ec15238dadf.html#f67)

[AnimationMixer](type-AnimationMixer.md) кэширует анимированные узлы. Он может не заметить, если узел исчезнет; `clear_caches` заставляет его обновить кэш снова.

<a id="entry-0f201c70b55f83"></a>

### `find_animation(animation: Animation) → StringName`

[animation_mixer.cpp, строка 428](../source/scene/279ec15238dadf.html#f26)

Модификаторы `const`

Возвращает ключ `animation` или пустой [StringName](type-StringName.md), если он не найден.

<a id="entry-12b88c7da71e7b"></a>

### `find_animation_library(animation: Animation) → StringName`

[animation_mixer.cpp, строка 285](../source/scene/279ec15238dadf.html#f17)

Модификаторы `const`

Возвращает ключ для [AnimationLibrary](type-AnimationLibrary.md), содержащий `animation`, или пустой [StringName](type-StringName.md), если он не найден.

<a id="entry-c303d338259ce4"></a>

### `get_animation(name: StringName) → Animation`

[animation_mixer.cpp, строка 409](../source/scene/279ec15238dadf.html#f23)

Модификаторы `const`

Возвращает [Animation](type-Animation.md) с ключом `name`. Если анимация не существует, возвращается `null` и регистрируется ошибка.

<a id="entry-19e5a1a316b50f"></a>

### `get_animation_library(name: StringName) → AnimationLibrary`

[animation_mixer.cpp, строка 266](../source/scene/279ec15238dadf.html#f15)

Модификаторы `const`

Возвращает первую [AnimationLibrary](type-AnimationLibrary.md) с ключом `name` или `null`, если не найдена.
Чтобы получить глобальную библиотеку анимации [AnimationMixer](type-AnimationMixer.md), используйте `get_animation_library("")`.

<a id="entry-a9f8d97ddb24aa"></a>

### `get_animation_library_list() → StringName[]`

[animation_mixer.cpp, строка 260](../source/scene/279ec15238dadf.html#f14)

Модификаторы `const`

Возвращает список сохраненных ключей библиотеки.

<a id="entry-23b0c825562f35"></a>

### `get_animation_list() → PackedStringArray`

[animation_mixer.cpp, строка 402](../source/scene/279ec15238dadf.html#f22)

Модификаторы `const`

Возвращает список сохраненных ключей анимации.

<a id="entry-d378a8120b77aa"></a>

### `get_root_motion_position() → Vector3`

[animation_mixer.cpp, строка 2141](../source/scene/279ec15238dadf.html#f72)

Модификаторы `const`

Извлеките дельту движения позиции с `root_motion_track` как [Vector3](type-Vector3.md), который можно использовать в другом месте.
Если `root_motion_track` не является путем к треку типа `Animation.TYPE_POSITION_3D`, возвращает `Vector3(0, 0, 0)`.
См. также `root_motion_track` и [RootMotionView](type-RootMotionView.md).
Самый простой пример — применение позиции к [CharacterBody3D](type-CharacterBody3D.md):



```gdscript
var current_rotation

func _process(delta):
	if Input.is_action_just_pressed("animate"):
		current_rotation = get_quaternion()
		state_machine.travel("Animate")
	var velocity = current_rotation * animation_tree.get_root_motion_position() / delta
	set_velocity(velocity)
	move_and_slide()
```



Используя это в сочетании с `get_root_motion_rotation_accumulator`, вы можете более правильно применить положение движения корня для учета вращения узла.



```gdscript
func _process(delta):
	if Input.is_action_just_pressed("animate"):
		state_machine.travel("Animate")
	set_quaternion(get_quaternion() * animation_tree.get_root_motion_rotation())
	var velocity = (animation_tree.get_root_motion_rotation_accumulator().inverse() * get_quaternion()) * animation_tree.get_root_motion_position() / delta
	set_velocity(velocity)
	move_and_slide()
```



Если `root_motion_local` равен `true`, возвращает предварительно умноженное значение смещения с инвертированным вращением.
В этом случае код можно записать следующим образом:



```gdscript
func _process(delta):
	if Input.is_action_just_pressed("animate"):
		state_machine.travel("Animate")
	set_quaternion(get_quaternion() * animation_tree.get_root_motion_rotation())
	var velocity = get_quaternion() * animation_tree.get_root_motion_position() / delta
	set_velocity(velocity)
	move_and_slide()
```

<a id="entry-8d8a43c0303ae5"></a>

### `get_root_motion_position_accumulator() → Vector3`

[animation_mixer.cpp, строка 2153](../source/scene/279ec15238dadf.html#f75)

Модификаторы `const`

Получите смешанное значение треков положения с `root_motion_track` как [Vector3](type-Vector3.md), которое можно использовать в другом месте.
Это полезно в случаях, когда вы хотите соблюдать начальные ключевые значения анимации.
Например, если анимация только с одним ключом `Vector3(0, 0, 0)` воспроизводится в предыдущем кадре, а затем анимация только с одним ключом `Vector3(1, 0, 1)` воспроизводится в следующем кадре, разницу можно вычислить следующим образом:



```gdscript
var prev_root_motion_position_accumulator

func _process(delta):
	if Input.is_action_just_pressed("animate"):
		state_machine.travel("Animate")
	var current_root_motion_position_accumulator = animation_tree.get_root_motion_position_accumulator()
	var difference = current_root_motion_position_accumulator - prev_root_motion_position_accumulator
	prev_root_motion_position_accumulator = current_root_motion_position_accumulator
	transform.origin += difference
```



Однако если анимация зацикливается, может произойти непреднамеренное дискретное изменение, поэтому это полезно только для некоторых простых случаев использования.

<a id="entry-71b667250d9679"></a>

### `get_root_motion_rotation() → Quaternion`

[animation_mixer.cpp, строка 2145](../source/scene/279ec15238dadf.html#f73)

Модификаторы `const`

Извлеките дельту движения вращения с `root_motion_track` как [Quaternion](type-Quaternion.md), который можно использовать в другом месте.
Если `root_motion_track` не является путем к треку типа `Animation.TYPE_ROTATION_3D`, возвращает `Quaternion(0, 0, 0, 1)`.
См. также `root_motion_track` и [RootMotionView](type-RootMotionView.md).
Самый простой пример — применение вращения к [CharacterBody3D](type-CharacterBody3D.md):



```gdscript
func _process(delta):
	if Input.is_action_just_pressed("animate"):
		state_machine.travel("Animate")
	set_quaternion(get_quaternion() * animation_tree.get_root_motion_rotation())
```

<a id="entry-797fe3850e4d58"></a>

### `get_root_motion_rotation_accumulator() → Quaternion`

[animation_mixer.cpp, строка 2157](../source/scene/279ec15238dadf.html#f76)

Модификаторы `const`

Извлеките смешанное значение треков вращения с [memberroot_motion_track] как [Quaternion](type-Quaternion.md), которое можно использовать в другом месте.
Это необходимо для правильного применения корневой позиции движения с учетом вращения. См. также `get_root_motion_position`.
Кроме того, это полезно в случаях, когда вы хотите соблюдать начальные ключевые значения анимации.
Например, если анимация только с одним ключом `Quaternion(0, 0, 0, 1)` воспроизводится в предыдущем кадре, а затем анимация только с одним ключом `Quaternion(0, 0.707, 0, 0.707)` воспроизводится в следующем кадре, разницу можно вычислить следующим образом:



```gdscript
var prev_root_motion_rotation_accumulator

func _process(delta):
	if Input.is_action_just_pressed("animate"):
		state_machine.travel("Animate")
	var current_root_motion_rotation_accumulator = animation_tree.get_root_motion_rotation_accumulator()
	var difference = prev_root_motion_rotation_accumulator.inverse() * current_root_motion_rotation_accumulator
	prev_root_motion_rotation_accumulator = current_root_motion_rotation_accumulator
	transform.basis *=  Basis(difference)
```



Однако если анимация зацикливается, может произойти непреднамеренное дискретное изменение, поэтому это полезно только для некоторых простых случаев использования.

<a id="entry-dbda5d52eb179f"></a>

### `get_root_motion_scale() → Vector3`

[animation_mixer.cpp, строка 2149](../source/scene/279ec15238dadf.html#f74)

Модификаторы `const`

Извлеките дельту движения масштаба с `root_motion_track` как [Vector3](type-Vector3.md), который можно использовать в другом месте.
Если `root_motion_track` не является путем к треку типа `Animation.TYPE_SCALE_3D`, возвращает `Vector3(0, 0, 0)`.
См. также `root_motion_track` и [RootMotionView](type-RootMotionView.md).
Самый простой пример — применение масштаба к [CharacterBody3D](type-CharacterBody3D.md):



```gdscript
var current_scale = Vector3(1, 1, 1)
var scale_accum = Vector3(1, 1, 1)

func _process(delta):
	if Input.is_action_just_pressed("animate"):
		current_scale = get_scale()
		scale_accum = Vector3(1, 1, 1)
		state_machine.travel("Animate")
	scale_accum += animation_tree.get_root_motion_scale()
	set_scale(current_scale * scale_accum)
```

<a id="entry-ab92d626853392"></a>

### `get_root_motion_scale_accumulator() → Vector3`

[animation_mixer.cpp, строка 2161](../source/scene/279ec15238dadf.html#f77)

Модификаторы `const`

Получите смешанное значение треков масштабирования с `root_motion_track` как [Vector3](type-Vector3.md), которое можно использовать в другом месте.
Например, если анимация только с одним ключом `Vector3(1, 1, 1)` воспроизводится в предыдущем кадре, а затем анимация только с одним ключом `Vector3(2, 2, 2)` воспроизводится в следующем кадре, разницу можно рассчитать следующим образом:



```gdscript
var prev_root_motion_scale_accumulator

func _process(delta):
	if Input.is_action_just_pressed("animate"):
		state_machine.travel("Animate")
	var current_root_motion_scale_accumulator = animation_tree.get_root_motion_scale_accumulator()
	var difference = current_root_motion_scale_accumulator - prev_root_motion_scale_accumulator
	prev_root_motion_scale_accumulator = current_root_motion_scale_accumulator
	transform.basis = transform.basis.scaled(difference)
```



Однако если анимация зацикливается, может произойти непреднамеренное дискретное изменение, поэтому это полезно только для некоторых простых случаев использования.

<a id="entry-55e9d12e984542"></a>

### `has_animation(name: StringName) → bool`

[animation_mixer.cpp, строка 424](../source/scene/279ec15238dadf.html#f25)

Модификаторы `const`

Возвращает `true`, если [AnimationMixer](type-AnimationMixer.md) хранит [Animation](type-Animation.md) с ключом `name`.

<a id="entry-4509b1771afd22"></a>

### `has_animation_library(name: StringName) → bool`

[animation_mixer.cpp, строка 275](../source/scene/279ec15238dadf.html#f16)

Модификаторы `const`

Возвращает `true`, если [AnimationMixer](type-AnimationMixer.md) хранит [AnimationLibrary](type-AnimationLibrary.md) с ключом `name`.

<a id="entry-678299a37fd529"></a>

### `remove_animation_library(name: StringName) → void`

[animation_mixer.cpp, строка 332](../source/scene/279ec15238dadf.html#f19)

Удаляет [AnimationLibrary](type-AnimationLibrary.md), связанный с ключом `name`.

<a id="entry-0a3a2a6b4b8905"></a>

### `rename_animation_library(name: StringName, newname: StringName) → void`

[animation_mixer.cpp, строка 355](../source/scene/279ec15238dadf.html#f20)

Перемещает [AnimationLibrary](type-AnimationLibrary.md), связанный с ключом `name`, в ключ `newname`.

## Свойства

<a id="entry-f5841686c20400"></a>

### `active`

Тип `bool` · Запись `set_active` · Чтение `is_active` · По умолчанию `true`

Если `true`, [AnimationMixer](type-AnimationMixer.md) будет выполнять обработку.

<a id="entry-fc464eaf693af6"></a>

### `audio_max_polyphony`

Тип `int` · Запись `set_audio_max_polyphony` · Чтение `get_audio_max_polyphony` · По умолчанию `32`

Количество возможных одновременных звуков для каждого из назначенных AudioStreamPlayers.
Например, если это значение равно `32` и анимация имеет две аудиодорожки, два назначенных [AudioStreamPlayer](type-AudioStreamPlayer.md) могут одновременно воспроизводить до `32` голосов каждый.

<a id="entry-03d8f5298b4894"></a>

### `callback_mode_discrete`

Тип `int` · Запись `set_callback_mode_discrete` · Чтение `get_callback_mode_discrete` · Перечисление `AnimationMixer.AnimationCallbackModeDiscrete` · По умолчанию `1`

Обычно дорожки можно установить на `Animation.UPDATE_DISCRETE` для редкого обновления, обычно при использовании ближайшей интерполяции.
Однако при смешивании с `Animation.UPDATE_CONTINUOUS` рассматриваются несколько результатов. `callback_mode_discrete` указывает это явно. См. также `AnimationCallbackModeDiscrete`.
Чтобы смешанные результаты выглядели хорошо, рекомендуется установить это на `ANIMATION_CALLBACK_MODE_DISCRETE_FORCE_CONTINUOUS` для обновления каждого кадра во время смешивания. Существуют другие значения для совместимости, и они хороши, если смешивания нет, но не так, могут создавать артефакты.

<a id="entry-92befaf8d51005"></a>

### `callback_mode_method`

Тип `int` · Запись `set_callback_mode_method` · Чтение `get_callback_mode_method` · Перечисление `AnimationMixer.AnimationCallbackModeMethod` · По умолчанию `0`

Режим вызова, используемый для треков «Вызов Метода».

<a id="entry-06b7423e6f3a8b"></a>

### `callback_mode_process`

Тип `int` · Запись `set_callback_mode_process` · Чтение `get_callback_mode_process` · Перечисление `AnimationMixer.AnimationCallbackModeProcess` · По умолчанию `1`

Уведомление о процессе, в котором необходимо обновить анимацию.

<a id="entry-a3490796aea82b"></a>

### `deterministic`

Тип `bool` · Запись `set_deterministic` · Чтение `is_deterministic` · По умолчанию `false`

Если `true`, смешивание использует детерминированный алгоритм. Общий вес не нормализуется, а результат накапливается с начальным значением (`0` или анимацией `"RESET"`, если она присутствует).
Это означает, что если общий объем смешивания равен `0.0`, результат равен анимации `"RESET"`. 
Если количество дорожек между смешанными анимациями отличается, анимация с отсутствующей дорожкой обрабатывается так, как если бы она имела начальное значение.
Если `false`, смешивание не использует детерминированный алгоритм. Общий вес нормализуется и всегда `1.0`. Если количество дорожек между смешанными анимациями отличается, ничего не делается для анимации, в которой отсутствует дорожка.
**Примечание:** В [AnimationTree](type-AnimationTree.md) смешивание с [AnimationNodeAdd2](type-AnimationNodeAdd2.md), [AnimationNodeAdd3](type-AnimationNodeAdd3.md), [AnimationNodeSub2](type-AnimationNodeSub2.md) или весом больше `1.0` может привести к неожиданным результатам.
Например, если [AnimationNodeAdd2](type-AnimationNodeAdd2.md) смешивает два узла с количеством `1.0`, то общий вес составит `2.0`, но он будет нормализован, чтобы сделать общее количество `1.0`, а результат будет равен [AnimationNodeBlend2](type-AnimationNodeBlend2.md) с количеством `0.5`.

<a id="entry-3271af7e6cca80"></a>

### `reset_on_save`

Тип `bool` · Запись `set_reset_on_save_enabled` · Чтение `is_reset_on_save_enabled` · По умолчанию `true`

Это используется редактором. Если установлено значение `true`, сцена будет сохранена с эффектами анимации сброса (анимация с ключом `"RESET"`), примененными так, как если бы она была перенесена на время 0, при этом редактор сохраняет значения, которые сцена имела до сохранения. 
Это делает более удобным предварительный просмотр и редактирование анимаций в редакторе, поскольку изменения в сцене не будут сохранены, пока они установлены в анимации сброса.

<a id="entry-1e4b6853343238"></a>

### `root_motion_local`

Тип `bool` · Запись `set_root_motion_local` · Чтение `is_root_motion_local` · По умолчанию `false`

Если `true`, значение `get_root_motion_position` извлекается как локальное значение перевода перед смешиванием. Другими словами, оно обрабатывается так, как будто перевод выполняется после поворота.

<a id="entry-6d67adce441759"></a>

### `root_motion_track`

Тип `NodePath` · Запись `set_root_motion_track` · Чтение `get_root_motion_track` · По умолчанию `NodePath("")`

Путь к дорожке анимации, используемой для корневого движения. Пути должны быть допустимыми путями дерева сцены к узлу и должны быть указаны, начиная с родительского узла узла, который будет воспроизводить анимацию. [Member root_motion_track] использует тот же формат, что и `Animation.track_set_path`, но обратите внимание, что должна быть указана кость.
Если дорожка имеет тип `Animation.TYPE_POSITION_3D`, `Animation.TYPE_ROTATION_3D` или `Animation.TYPE_SCALE_3D`, преобразование будет визуально отменено, и анимация будет казаться оставшейся на месте. См. также `get_root_motion_position`, `get_root_motion_rotation`, `get_root_motion_scale` и [RootMotionView](type-RootMotionView.md).

<a id="entry-9f022e53197cce"></a>

### `root_node`

Тип `NodePath` · Запись `set_root_node` · Чтение `get_root_node` · По умолчанию `NodePath("..")`

Узел, на который ссылается путь узла, будет отправлен.

## Сигналы

<a id="entry-9dd05fd65f5858"></a>

### `animation_finished(anim_name: StringName)`

Уведомляет об окончании воспроизведения анимации.
**Примечание:** Этот сигнал не выдается, если анимация зацикливается.

<a id="entry-aac29ed5759deb"></a>

### `animation_libraries_updated()`

Уведомляет об изменении библиотек анимации.

<a id="entry-1b315deeadbe42"></a>

### `animation_list_changed()`

Уведомляет об изменении списка анимаций.

<a id="entry-82d90492cb5f43"></a>

### `animation_started(anim_name: StringName)`

Уведомляет о начале воспроизведения анимации.
**Примечание:** Этот сигнал не выдаётся, если анимация повторяется.

<a id="entry-79b27b12247e49"></a>

### `caches_cleared()`

Уведомляет об очистке кэшей автоматически или вручную с помощью `clear_caches`.

<a id="entry-e7abbe5961a2c7"></a>

### `mixer_applied()`

Уведомляет, когда соответствующий результат смешивания был применен к целевым объектам.

<a id="entry-9f43edea670d9a"></a>

### `mixer_updated()`

Уведомляет об обновлении процесса, связанного с свойством.

## Константы и перечисления

<a id="entry-83798afd0c8e5d"></a>

### `ANIMATION_CALLBACK_MODE_PROCESS_PHYSICS`

Значение `0` · Перечисление `AnimationCallbackModeProcess`

Анимация процесса во время физических кадров (см. `Node.NOTIFICATION_INTERNAL_PHYSICS_PROCESS`). Это особенно полезно при анимации физических тел.

<a id="entry-48cfa7d6307424"></a>

### `ANIMATION_CALLBACK_MODE_PROCESS_IDLE`

Значение `1` · Перечисление `AnimationCallbackModeProcess`

Анимация процесса во время кадров процесса (см. `Node.NOTIFICATION_INTERNAL_PROCESS`).

<a id="entry-7e866550e35998"></a>

### `ANIMATION_CALLBACK_MODE_PROCESS_MANUAL`

Значение `2` · Перечисление `AnimationCallbackModeProcess`

Не обрабатывать анимацию. Используйте `advance` для ручной обработки анимации.

<a id="entry-87fa45d801d7e9"></a>

### `ANIMATION_CALLBACK_MODE_METHOD_DEFERRED`

Значение `0` · Перечисление `AnimationCallbackModeMethod`

Пакетные вызовы методов во время процесса анимации, затем вызовы после обработки событий. Это позволяет избежать ошибок, связанных с удалением узлов или изменением AnimationPlayer во время воспроизведения.

<a id="entry-ba65bf5c9f2052"></a>

### `ANIMATION_CALLBACK_MODE_METHOD_IMMEDIATE`

Значение `1` · Перечисление `AnimationCallbackModeMethod`

Вызывайте методы немедленно при достижении их в анимации.

<a id="entry-4b8b20ef580528"></a>

### `ANIMATION_CALLBACK_MODE_DISCRETE_DOMINANT`

Значение `0` · Перечисление `AnimationCallbackModeDiscrete`

Значение дорожки `Animation.UPDATE_DISCRETE` имеет приоритет при смешивании значений дорожки `Animation.UPDATE_CONTINUOUS` или `Animation.UPDATE_CAPTURE` и значений дорожки `Animation.UPDATE_DISCRETE`.

<a id="entry-729af62ac6949a"></a>

### `ANIMATION_CALLBACK_MODE_DISCRETE_RECESSIVE`

Значение `1` · Перечисление `AnimationCallbackModeDiscrete`

Значение дорожки `Animation.UPDATE_CONTINUOUS` или `Animation.UPDATE_CAPTURE` имеет приоритет при смешивании значений дорожки `Animation.UPDATE_CONTINUOUS` или `Animation.UPDATE_CAPTURE` и значений дорожки `Animation.UPDATE_DISCRETE`. Это поведение по умолчанию для [AnimationPlayer](type-AnimationPlayer.md).

<a id="entry-5c0b3d3729999e"></a>

### `ANIMATION_CALLBACK_MODE_DISCRETE_FORCE_CONTINUOUS`

Значение `2` · Перечисление `AnimationCallbackModeDiscrete`

Всегда обрабатывайте значение дорожки `Animation.UPDATE_DISCRETE` как `Animation.UPDATE_CONTINUOUS` с `Animation.INTERPOLATION_NEAREST`. Это поведение по умолчанию для [AnimationTree](type-AnimationTree.md).
Если дорожка значений имеет неинтерполируемые значения типа ключа, она внутренне преобразуется для использования `ANIMATION_CALLBACK_MODE_DISCRETE_RECESSIVE` с `Animation.UPDATE_DISCRETE`.
Список неинтерполируемых типов:
- `@GlobalScope.TYPE_NIL`
- `@GlobalScope.TYPE_NODE_PATH`
- `@GlobalScope.TYPE_RID`
- `@GlobalScope.TYPE_OBJECT`
- `@GlobalScope.TYPE_CALLABLE`
- `@GlobalScope.TYPE_SIGNAL`
- `@GlobalScope.TYPE_DICTIONARY`
- `@GlobalScope.TYPE_PACKED_BYTE_ARRAY`
`@GlobalScope.TYPE_BOOL` и `@GlobalScope.TYPE_INT` обрабатываются как `@GlobalScope.TYPE_FLOAT` во время смешивания и округляются при получении результата.
То же самое касается массивов и векторов, например, `@GlobalScope.TYPE_PACKED_INT32_ARRAY` или `@GlobalScope.TYPE_VECTOR2I`, они обрабатываются как `@GlobalScope.TYPE_PACKED_FLOAT32_ARRAY` или `@GlobalScope.TYPE_VECTOR2`. Также обратите внимание, что для массивов размер также интерполируется.
`@GlobalScope.TYPE_STRING` и `@GlobalScope.TYPE_STRING_NAME` интерполируются между кодами символов и длинами, но обратите внимание, что есть разница в алгоритме между интерполяцией между ключами и интерполяцией путем смешивания.

## Дополнительные методы в дампе Windows

<a id="entry-9734aa98e35242"></a>

### `set_active(active: bool) → void`

[animation_mixer.cpp, строка 468](../source/scene/279ec15238dadf.html#f28)

Записывает значение свойства `active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8972ae2c09f62a"></a>

### `is_active() → bool`

[animation_mixer.cpp, строка 482](../source/scene/279ec15238dadf.html#f29)

Возвращает значение свойства `active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20aa1d3ccfd1ab"></a>

### `set_deterministic(deterministic: bool) → void`

[animation_mixer.cpp, строка 495](../source/scene/279ec15238dadf.html#f32)

Записывает значение свойства `deterministic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d9d5baffe65371"></a>

### `is_deterministic() → bool`

[animation_mixer.cpp, строка 500](../source/scene/279ec15238dadf.html#f33)

Возвращает значение свойства `deterministic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-76c4097bf5e618"></a>

### `set_root_node(path: NodePath) → void`

[animation_mixer.cpp, строка 486](../source/scene/279ec15238dadf.html#f30)

Записывает значение свойства `root_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee4fda75d3208a"></a>

### `get_root_node() → NodePath`

[animation_mixer.cpp, строка 491](../source/scene/279ec15238dadf.html#f31)

Возвращает значение свойства `root_node`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7e299773572e69"></a>

### `set_callback_mode_process(mode: enum::AnimationMixer.AnimationCallbackModeProcess) → void`

[animation_mixer.cpp, строка 504](../source/scene/279ec15238dadf.html#f34)

Записывает значение свойства `callback_mode_process`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8f57323c6b9986"></a>

### `get_callback_mode_process() → enum::AnimationMixer.AnimationCallbackModeProcess`

[animation_mixer.cpp, строка 521](../source/scene/279ec15238dadf.html#f35)

Возвращает значение свойства `callback_mode_process`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c437748a6e8e8d"></a>

### `set_callback_mode_method(mode: enum::AnimationMixer.AnimationCallbackModeMethod) → void`

[animation_mixer.cpp, строка 525](../source/scene/279ec15238dadf.html#f36)

Записывает значение свойства `callback_mode_method`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a64d0119ee392"></a>

### `get_callback_mode_method() → enum::AnimationMixer.AnimationCallbackModeMethod`

[animation_mixer.cpp, строка 530](../source/scene/279ec15238dadf.html#f37)

Возвращает значение свойства `callback_mode_method`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-09a2325003bb2a"></a>

### `set_callback_mode_discrete(mode: enum::AnimationMixer.AnimationCallbackModeDiscrete) → void`

[animation_mixer.cpp, строка 534](../source/scene/279ec15238dadf.html#f38)

Записывает значение свойства `callback_mode_discrete`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ca44f96ec4f29"></a>

### `get_callback_mode_discrete() → enum::AnimationMixer.AnimationCallbackModeDiscrete`

[animation_mixer.cpp, строка 540](../source/scene/279ec15238dadf.html#f39)

Возвращает значение свойства `callback_mode_discrete`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ce3ea7cb0a7459"></a>

### `set_audio_max_polyphony(max_polyphony: int) → void`

[animation_mixer.cpp, строка 544](../source/scene/279ec15238dadf.html#f40)

Записывает значение свойства `audio_max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-75dfd3869394e2"></a>

### `get_audio_max_polyphony() → int`

[animation_mixer.cpp, строка 549](../source/scene/279ec15238dadf.html#f41)

Возвращает значение свойства `audio_max_polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e954ffa97c9ccb"></a>

### `set_root_motion_track(path: NodePath) → void`

[animation_mixer.cpp, строка 2124](../source/scene/279ec15238dadf.html#f68)

Записывает значение свойства `root_motion_track`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bb0e3475f9deca"></a>

### `get_root_motion_track() → NodePath`

[animation_mixer.cpp, строка 2129](../source/scene/279ec15238dadf.html#f69)

Возвращает значение свойства `root_motion_track`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ffed6ac9525c8a"></a>

### `set_root_motion_local(enabled: bool) → void`

[animation_mixer.cpp, строка 2133](../source/scene/279ec15238dadf.html#f70)

Записывает значение свойства `root_motion_local`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-010b04d5455ead"></a>

### `is_root_motion_local() → bool`

[animation_mixer.cpp, строка 2137](../source/scene/279ec15238dadf.html#f71)

Возвращает значение свойства `root_motion_local`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ff64fa34e8d158"></a>

### `set_reset_on_save_enabled(enabled: bool) → void`

[animation_mixer.cpp, строка 2169](../source/scene/279ec15238dadf.html#f78)

Записывает значение свойства `reset_on_save`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dcd46c969ea89d"></a>

### `is_reset_on_save_enabled() → bool`

[animation_mixer.cpp, строка 2173](../source/scene/279ec15238dadf.html#f79)

Возвращает значение свойства `reset_on_save`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_mixer.compat.inc](../source/scene/ea4d4ed9b89f4c.html)
- [scene/animation/animation_mixer.cpp](../source/scene/279ec15238dadf.html)
- [scene/animation/animation_mixer.h](../source/scene/98384ce9e6e232.html)
