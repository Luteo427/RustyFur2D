# AnimationNodeStateMachinePlayback

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeStateMachinePlayback.xml)

Обеспечивает управление воспроизведением для [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md).

Позволяет управлять конечными автоматами [AnimationTree](type-AnimationTree.md), созданными с помощью [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md). Извлечь с помощью `$AnimationTree.get("parameters/playback")`.



```gdscript
var state_machine = $AnimationTree.get("parameters/playback")
state_machine.travel("some_state")
```




```csharp
var stateMachine = GetNode<AnimationTree>("AnimationTree").Get("parameters/playback").As<AnimationNodeStateMachinePlayback>();
stateMachine.Travel("some_state");
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Методы

<a id="entry-be06124e12684e"></a>

### `get_current_length() → float`

[animation_node_state_machine.cpp, строка 337](../source/scene/9176faca3ecbeb.html#f38)

Модификаторы `const`

Возвращает текущую длину состояния.
**Примечание:** Возможно, что любой [AnimationRootNode](type-AnimationRootNode.md) может быть как узлами, так и анимациями. Это означает, что в одном состоянии может быть несколько анимаций. Какая длина анимации имеет приоритет, зависит от узлов, подключенных внутри него. Кроме того, если переход не сбрасывается, будет возвращена оставшаяся длина в этой точке.

<a id="entry-321e8cef326135"></a>

### `get_current_node() → StringName`

[animation_node_state_machine.cpp, строка 317](../source/scene/9176faca3ecbeb.html#f33)

Модификаторы `const`

Возвращает текущее состояние воспроизводимой анимации.
**Примечание:** При использовании кроссфейда текущее состояние меняется на следующее состояние сразу после начала кроссфейда.

<a id="entry-a484a626af77d3"></a>

### `get_current_play_position() → float`

Модификаторы `const`

Возвращает позицию воспроизведения в текущем состоянии анимации.

<a id="entry-443f2c4484f59a"></a>

### `get_fading_from_length() → float`

[animation_node_state_machine.cpp, строка 345](../source/scene/9176faca3ecbeb.html#f40)

Модификаторы `const`

Возвращает длительность состояния воспроизведения узла из `get_fading_from_node`. Возвращает `0`, если затухание анимации не происходит.

<a id="entry-41841ff599b806"></a>

### `get_fading_from_node() → StringName`

[animation_node_state_machine.cpp, строка 321](../source/scene/9176faca3ecbeb.html#f34)

Модификаторы `const`

Возвращает начальное состояние текущей затухающей анимации.

<a id="entry-672f334a510aab"></a>

### `get_fading_from_play_position() → float`

Модификаторы `const`

Возвращает позицию воспроизведения узла из `get_fading_from_node`. Возвращает `0`, если анимация затухания не происходит.

<a id="entry-463b66acd83cfb"></a>

### `get_fading_length() → float`

Модификаторы `const`

Возвращает длительность текущей анимации затухания. Возвращает `0`, если анимация затухания не выполняется.

<a id="entry-e132523f9890a2"></a>

### `get_fading_position() → float`

Модификаторы `const`

Возвращает позицию воспроизведения текущей анимации затухания. Возвращает `0`, если анимация затухания не выполняется.

<a id="entry-3223cd3c8fefbb"></a>

### `get_travel_path() → StringName[]`

[animation_node_state_machine.cpp, строка 325](../source/scene/9176faca3ecbeb.html#f35)

Модификаторы `const`

Возвращает текущий путь перемещения, рассчитанный внутренним алгоритмом A*.

<a id="entry-53ec4b3c5fe9c1"></a>

### `is_playing() → bool`

[animation_node_state_machine.cpp, строка 309](../source/scene/9176faca3ecbeb.html#f31)

Модификаторы `const`

Возвращает `true`, если анимация воспроизводится.

<a id="entry-e58d6e3173d307"></a>

### `next() → void`

[animation_node_state_machine.cpp, строка 277](../source/scene/9176faca3ecbeb.html#f25)

Если есть следующий путь посредством перемещения или автоматического продвижения, немедленно переходит из текущего состояния в следующее состояние.

<a id="entry-52c9f70e043ed9"></a>

### `start(node: StringName, reset: bool = true) → void`

[animation_node_state_machine.cpp, строка 271](../source/scene/9176faca3ecbeb.html#f24)

Начинает воспроизведение заданной анимации.
Если `reset` равен `true`, анимация воспроизводится с начала.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[animation_node_state_machine.cpp, строка 282](../source/scene/9176faca3ecbeb.html#f26)

Останавливает текущую анимацию.

<a id="entry-45f45e5205e627"></a>

### `travel(to_node: StringName, reset_on_teleport: bool = true) → void`

[animation_node_state_machine.cpp, строка 265](../source/scene/9176faca3ecbeb.html#f23)

Переход из текущего состояния в другое по кратчайшему пути.
Если путь не соединяется с текущим состоянием, анимация будет воспроизводиться после телепортации состояния.
Если `reset_on_teleport` равен `true`, анимация воспроизводится с начала, когда путешествие вызывает телепортацию.

## Свойства

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `true`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для AnimationNodeStateMachinePlayback.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Сигналы

<a id="entry-78c8efe6f8d751"></a>

### `state_finished(state: StringName)`

Генерируется, когда `state` завершает воспроизведение. Если `state` — это конечный автомат, установленный в групповой режим, его сигналы передаются с префиксом его имени.
Если используется плавный переход, он срабатывает, когда влияние анимации `get_fading_from_node` прекращается.

<a id="entry-9bcfa219de2dbb"></a>

### `state_started(state: StringName)`

Генерируется, когда `state` начинает воспроизведение. Если `state` — это конечный автомат, установленный в групповой режим, его сигналы передаются с префиксом его имени.

## Реализация в исходниках

- [scene/animation/animation_node_state_machine.cpp](../source/scene/9176faca3ecbeb.html)
