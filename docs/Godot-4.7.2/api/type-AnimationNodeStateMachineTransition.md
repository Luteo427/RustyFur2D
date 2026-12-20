# AnimationNodeStateMachineTransition

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeStateMachineTransition.xml)

Переход внутри [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md), соединяющий два [AnimationRootNode](type-AnimationRootNode.md)-ов.

Путь, сгенерированный при использовании `AnimationNodeStateMachinePlayback.travel`, ограничен узлами, соединенными [AnimationNodeStateMachineTransition](type-AnimationNodeStateMachineTransition.md).
Вы можете подробно задать время и условия перехода.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Свойства

<a id="entry-e84c1eec300efe"></a>

### `advance_condition`

Тип `StringName` · Запись `set_advance_condition` · Чтение `get_advance_condition` · По умолчанию `&""`

Включите автоматическое продвижение, когда задано это условие. Предоставленное имя станет булевым параметром в [AnimationTree](type-AnimationTree.md), которым можно управлять из кода (см. [Использование AnimationTree](../manual/tutorials/animation/animation_tree.html#controlling-from-code)). Например, если `AnimationTree.tree_root` является [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md), а `advance_condition` установлен в `"idle"`:



```gdscript
$animation_tree.set("parameters/conditions/idle", is_on_floor and (linear_velocity.x == 0))
```




```csharp
GetNode<AnimationTree>("animation_tree").Set("parameters/conditions/idle", IsOnFloor && (LinearVelocity.X == 0));
```

<a id="entry-3b5def48710808"></a>

### `advance_expression`

Тип `String` · Запись `set_advance_expression` · Чтение `get_advance_expression` · По умолчанию `""`

Используйте выражение как условие для переходов между состояниями машины. Можно создавать сложные условия продвижения анимации для переключения между состояниями и обеспечивает гораздо большую гибкость для создания сложных машин состояний путем прямого взаимодействия с кодом скрипта.

<a id="entry-731338c8416ce8"></a>

### `advance_mode`

Тип `int` · Запись `set_advance_mode` · Чтение `get_advance_mode` · Перечисление `AnimationNodeStateMachineTransition.AdvanceMode` · По умолчанию `1`

Определяет, следует ли отключить переход, включить его при использовании `AnimationNodeStateMachinePlayback.travel` или выполнить переход автоматически, если проверки `advance_condition` и `advance_expression` равны `true` (если назначено).

<a id="entry-9c720d3d275c4d"></a>

### `break_loop_at_end`

Тип `bool` · Запись `set_break_loop_at_end` · Чтение `is_loop_broken_at_end` · По умолчанию `false`

Если `true`, прерывает цикл в конце цикла перехода, даже если анимация зациклена.

<a id="entry-27ec1fb58a5382"></a>

### `priority`

Тип `int` · Запись `set_priority` · Чтение `get_priority` · По умолчанию `1`

Переходы с более низким приоритетом предпочтительны при перемещении по дереву с помощью `AnimationNodeStateMachinePlayback.travel` или `advance_mode` установлен в `ADVANCE_MODE_AUTO`.

<a id="entry-90479a3b1241fd"></a>

### `reset`

Тип `bool` · Запись `set_reset` · Чтение `is_reset` · По умолчанию `true`

Если `true`, то при переключении анимация назначения воспроизводится с начала.

<a id="entry-01988e4793e401"></a>

### `switch_mode`

Тип `int` · Запись `set_switch_mode` · Чтение `get_switch_mode` · Перечисление `AnimationNodeStateMachineTransition.SwitchMode` · По умолчанию `0`

Тип перехода.

<a id="entry-b8853f13f714ea"></a>

### `xfade_curve`

Тип `Curve` · Запись `set_xfade_curve` · Чтение `get_xfade_curve`

Кривая плавности для лучшего контроля над кроссфейдом (cross-fade) между этим состоянием и следующим. Должна быть единицей [Кривая].

<a id="entry-6cec17e929b2a8"></a>

### `xfade_time`

Тип `float` · Запись `set_xfade_time` · Чтение `get_xfade_time` · По умолчанию `0.0`

Время для перехода между этим состоянием и следующим.
**Примечание:** [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md) переходит в текущее состояние сразу после начала перехода. Точное оставшееся время можно вывести только из основной анимации. Когда [AnimationNodeOutput](type-AnimationNodeOutput.md) считается самым верхним по потоку, то `xfade_time` не масштабируется в зависимости от дельты нижнего потока. См. также `AnimationNodeOneShot.fadeout_time`.

## Сигналы

<a id="entry-513f13fe76fa5f"></a>

### `advance_condition_changed()`

Вызывается при изменении `advance_condition`.

## Константы и перечисления

<a id="entry-517b97badeab9f"></a>

### `SWITCH_MODE_IMMEDIATE`

Значение `0` · Перечисление `SwitchMode`

Немедленно переключиться на следующее состояние. Текущее состояние закончится и сольется с началом нового.

<a id="entry-df7e9e8d92aabf"></a>

### `SWITCH_MODE_SYNC`

Значение `1` · Перечисление `SwitchMode`

Немедленно переключиться на следующее состояние, но новое состояние будет искаться в позиции воспроизведения старого состояния.

<a id="entry-05d07884040a17"></a>

### `SWITCH_MODE_AT_END`

Значение `2` · Перечисление `SwitchMode`

Дождитесь окончания воспроизведения текущего состояния, затем переключитесь на начало анимации следующего состояния.

<a id="entry-8b788b7f8a4870"></a>

### `ADVANCE_MODE_DISABLED`

Значение `0` · Перечисление `AdvanceMode`

Не используйте этот переход.

<a id="entry-be12ef0b690392"></a>

### `ADVANCE_MODE_ENABLED`

Значение `1` · Перечисление `AdvanceMode`

Используйте этот переход только во время `AnimationNodeStateMachinePlayback.travel`.

<a id="entry-f315e3de7121a5"></a>

### `ADVANCE_MODE_AUTO`

Значение `2` · Перечисление `AdvanceMode`

Автоматически использовать этот переход, если проверки `advance_condition` и `advance_expression` равны `true` (если назначено).

## Дополнительные методы в дампе Windows

<a id="entry-bfc42ae8e71d80"></a>

### `set_switch_mode(mode: enum::AnimationNodeStateMachineTransition.SwitchMode) → void`

[animation_node_state_machine.cpp, строка 39](../source/scene/9176faca3ecbeb.html#f0)

Записывает значение свойства `switch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-44f1d160a3d798"></a>

### `get_switch_mode() → enum::AnimationNodeStateMachineTransition.SwitchMode`

[animation_node_state_machine.cpp, строка 43](../source/scene/9176faca3ecbeb.html#f1)

Возвращает значение свойства `switch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f82f978894b5c9"></a>

### `set_advance_mode(mode: enum::AnimationNodeStateMachineTransition.AdvanceMode) → void`

[animation_node_state_machine.cpp, строка 47](../source/scene/9176faca3ecbeb.html#f2)

Записывает значение свойства `advance_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-817eca03363587"></a>

### `get_advance_mode() → enum::AnimationNodeStateMachineTransition.AdvanceMode`

[animation_node_state_machine.cpp, строка 51](../source/scene/9176faca3ecbeb.html#f3)

Возвращает значение свойства `advance_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6b837123ca130f"></a>

### `set_advance_condition(name: StringName) → void`

[animation_node_state_machine.cpp, строка 55](../source/scene/9176faca3ecbeb.html#f4)

Записывает значение свойства `advance_condition`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-64546116509af9"></a>

### `get_advance_condition() → StringName`

[animation_node_state_machine.cpp, строка 67](../source/scene/9176faca3ecbeb.html#f5)

Возвращает значение свойства `advance_condition`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-408242841c1639"></a>

### `set_xfade_time(secs: float) → void`

[animation_node_state_machine.cpp, строка 95](../source/scene/9176faca3ecbeb.html#f9)

Записывает значение свойства `xfade_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cff1af2355852d"></a>

### `get_xfade_time() → float`

[animation_node_state_machine.cpp, строка 101](../source/scene/9176faca3ecbeb.html#f10)

Возвращает значение свойства `xfade_time`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-198e646bfe76c2"></a>

### `set_xfade_curve(curve: Curve) → void`

[animation_node_state_machine.cpp, строка 105](../source/scene/9176faca3ecbeb.html#f11)

Записывает значение свойства `xfade_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-102dc62d623afe"></a>

### `get_xfade_curve() → Curve`

[animation_node_state_machine.cpp, строка 110](../source/scene/9176faca3ecbeb.html#f12)

Возвращает значение свойства `xfade_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-688de3f001ac07"></a>

### `set_break_loop_at_end(enable: bool) → void`

[animation_node_state_machine.cpp, строка 114](../source/scene/9176faca3ecbeb.html#f13)

Записывает значение свойства `break_loop_at_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26dafeff3c314a"></a>

### `is_loop_broken_at_end() → bool`

[animation_node_state_machine.cpp, строка 119](../source/scene/9176faca3ecbeb.html#f14)

Возвращает значение свойства `break_loop_at_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3ab6fc896862da"></a>

### `set_reset(reset: bool) → void`

[animation_node_state_machine.cpp, строка 123](../source/scene/9176faca3ecbeb.html#f15)

Записывает значение свойства `reset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b5c5c0890ec595"></a>

### `is_reset() → bool`

[animation_node_state_machine.cpp, строка 128](../source/scene/9176faca3ecbeb.html#f16)

Возвращает значение свойства `reset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-172171612e160f"></a>

### `set_priority(priority: int) → void`

[animation_node_state_machine.cpp, строка 132](../source/scene/9176faca3ecbeb.html#f17)

Записывает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f43bedd46ae6db"></a>

### `get_priority() → int`

[animation_node_state_machine.cpp, строка 137](../source/scene/9176faca3ecbeb.html#f18)

Возвращает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec0c966a4676c9"></a>

### `set_advance_expression(text: String) → void`

[animation_node_state_machine.cpp, строка 75](../source/scene/9176faca3ecbeb.html#f7)

Записывает значение свойства `advance_expression`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d72a6e5bf2776d"></a>

### `get_advance_expression() → String`

[animation_node_state_machine.cpp, строка 91](../source/scene/9176faca3ecbeb.html#f8)

Возвращает значение свойства `advance_expression`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_node_state_machine.cpp](../source/scene/9176faca3ecbeb.html)
