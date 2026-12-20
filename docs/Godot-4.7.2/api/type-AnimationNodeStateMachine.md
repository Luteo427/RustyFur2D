# AnimationNodeStateMachine

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationRootNode](type-AnimationRootNode.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeStateMachine.xml)

Конечный автомат с несколькими [AnimationRootNode](type-AnimationRootNode.md), используемый [AnimationTree](type-AnimationTree.md).

Содержит несколько [AnimationRootNode](type-AnimationRootNode.md), представляющих состояния анимации, соединенные в граф. Переходы состояний можно настроить так, чтобы они происходили автоматически или через код, используя алгоритм кратчайшего пути. Извлеките объект [AnimationNodeStateMachinePlayback](type-AnimationNodeStateMachinePlayback.md) из узла [AnimationTree](type-AnimationTree.md), чтобы управлять им программно.



```gdscript
var state_machine = $AnimationTree.get("parameters/playback")
state_machine.travel("some_state")
```




```csharp
var stateMachine = GetNode<AnimationTree>("AnimationTree").Get("parameters/playback") as AnimationNodeStateMachinePlayback;
stateMachine.Travel("some_state");
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Методы

<a id="entry-86d41f43f3fb49"></a>

### `add_node(name: StringName, node: AnimationNode, position: Vector2 = Vector2(0, 0)) → void`

[animation_node_state_machine.cpp, строка 1303](../source/scene/9176faca3ecbeb.html#f73)

Добавляет новый узел анимации в график. [Позиция параметра] используется для отображения в редакторе.

<a id="entry-d3fbe58a5231f0"></a>

### `add_transition(from: StringName, to: StringName, transition: AnimationNodeStateMachineTransition) → void`

[animation_node_state_machine.cpp, строка 1559](../source/scene/9176faca3ecbeb.html#f98)

Добавляет переход между заданными узлами анимации.

<a id="entry-c9f67a771c7a67"></a>

### `get_graph_offset() → Vector2`

[animation_node_state_machine.cpp, строка 1645](../source/scene/9176faca3ecbeb.html#f108)

Модификаторы `const`

Возвращает смещение отрисовки графика. Используется для отображения в редакторе.

<a id="entry-e4afc34cbed348"></a>

### `get_node(name: StringName) → AnimationNode`

[animation_node_state_machine.cpp, строка 1374](../source/scene/9176faca3ecbeb.html#f82)

Модификаторы `const`

Возвращает узел анимации с заданным именем.

<a id="entry-cfa9b29513953c"></a>

### `get_node_list() → StringName[]`

[animation_node_state_machine.cpp, строка 1470](../source/scene/9176faca3ecbeb.html#f89)

Модификаторы `const`

Возвращает список, содержащий имена всех узлов анимации в этом конечном автомате.

<a id="entry-cd2f39494f7597"></a>

### `get_node_name(node: AnimationNode) → StringName`

[animation_node_state_machine.cpp, строка 1380](../source/scene/9176faca3ecbeb.html#f83)

Модификаторы `const`

Возвращает имя указанного узла анимации.

<a id="entry-e149a16fa34447"></a>

### `get_node_position(name: StringName) → Vector2`

[animation_node_state_machine.cpp, строка 1800](../source/scene/9176faca3ecbeb.html#f118)

Модификаторы `const`

Возвращает координаты указанного узла анимации. Используется для отображения в редакторе.

<a id="entry-18679d5bc016fb"></a>

### `get_transition(idx: int) → AnimationNodeStateMachineTransition`

[animation_node_state_machine.cpp, строка 1588](../source/scene/9176faca3ecbeb.html#f99)

Модификаторы `const`

Возвращает указанный переход.

<a id="entry-5136558323a1ae"></a>

### `get_transition_count() → int`

[animation_node_state_machine.cpp, строка 1613](../source/scene/9176faca3ecbeb.html#f103)

Модификаторы `const`

Возвращает количество соединений в графике.

<a id="entry-bcf0fd9a8e7991"></a>

### `get_transition_from(idx: int) → StringName`

[animation_node_state_machine.cpp, строка 1593](../source/scene/9176faca3ecbeb.html#f100)

Модификаторы `const`

Возвращает начальный узел указанного перехода.

<a id="entry-79f48cbd0da1bf"></a>

### `get_transition_to(idx: int) → StringName`

[animation_node_state_machine.cpp, строка 1598](../source/scene/9176faca3ecbeb.html#f101)

Модификаторы `const`

Возвращает конечный узел указанного перехода.

<a id="entry-68807f07df8f1f"></a>

### `has_node(name: StringName) → bool`

[animation_node_state_machine.cpp, строка 1407](../source/scene/9176faca3ecbeb.html#f85)

Модификаторы `const`

Возвращает `true`, если граф содержит заданный узел анимации.

<a id="entry-f946c7ab8ef15a"></a>

### `has_transition(from: StringName, to: StringName) → bool`

[animation_node_state_machine.cpp, строка 1490](../source/scene/9176faca3ecbeb.html#f91)

Модификаторы `const`

Возвращает `true`, если между заданными узлами анимации существует переход.

<a id="entry-eda2188fa75012"></a>

### `remove_node(name: StringName) → void`

[animation_node_state_machine.cpp, строка 1411](../source/scene/9176faca3ecbeb.html#f86)

Удаляет указанный узел анимации из графика.

<a id="entry-2405bacc73ad2a"></a>

### `remove_transition(from: StringName, to: StringName) → void`

[animation_node_state_machine.cpp, строка 1617](../source/scene/9176faca3ecbeb.html#f104)

Удаляет переход между двумя указанными узлами анимации.

<a id="entry-eecd1df724e0c2"></a>

### `remove_transition_by_index(idx: int) → void`

[animation_node_state_machine.cpp, строка 1626](../source/scene/9176faca3ecbeb.html#f105)

Удаляет указанный переход по индексу.

<a id="entry-81e537638b2afc"></a>

### `rename_node(name: StringName, new_name: StringName) → void`

[animation_node_state_machine.cpp, строка 1438](../source/scene/9176faca3ecbeb.html#f87)

Переименовывает указанный узел анимации.

<a id="entry-6ad27b475744c9"></a>

### `replace_node(name: StringName, node: AnimationNode) → void`

[animation_node_state_machine.cpp, строка 1319](../source/scene/9176faca3ecbeb.html#f74)

Заменяет заданный узел анимации новым узлом анимации.

<a id="entry-67098cdd6367da"></a>

### `set_graph_offset(offset: Vector2) → void`

[animation_node_state_machine.cpp, строка 1641](../source/scene/9176faca3ecbeb.html#f107)

Устанавливает смещение отрисовки графика. Используется для отображения в редакторе.

<a id="entry-9ab3b685d93e69"></a>

### `set_node_position(name: StringName, position: Vector2) → void`

[animation_node_state_machine.cpp, строка 1795](../source/scene/9176faca3ecbeb.html#f117)

Задает координаты узла анимации. Используется для отображения в редакторе.

## Свойства

<a id="entry-1aef788e0824bf"></a>

### `allow_transition_to_self`

Тип `bool` · Запись `set_allow_transition_to_self` · Чтение `is_allow_transition_to_self` · По умолчанию `false`

Если `true`, разрешает телепортацию в собственное состояние с помощью `AnimationNodeStateMachinePlayback.travel`. Когда опция сброса включена в `AnimationNodeStateMachinePlayback.travel`, анимация перезапускается. Если `false`, при телепортации в собственное состояние ничего не происходит.

<a id="entry-e0ed10207a537b"></a>

### `reset_ends`

Тип `bool` · Запись `set_reset_ends` · Чтение `are_ends_reset` · По умолчанию `false`

Если `true`, обрабатывайте кроссфейд (cross-fade) к начальному и конечному узлам как смешение с анимацией RESET.
В большинстве случаев, когда дополнительные кроссфейды выполняются в родительском [AnimationNode](type-AnimationNode.md) конечного автомата, установка этого свойства в `false` и сопоставление времени кроссфейда родительского [AnimationNode](type-AnimationNode.md) и начального и конечного узлов конечного автомата дает хорошие результаты.

<a id="entry-7d2ec9402c5052"></a>

### `state_machine_type`

Тип `int` · Запись `set_state_machine_type` · Чтение `get_state_machine_type` · Перечисление `AnimationNodeStateMachine.StateMachineType` · По умолчанию `0`

Это свойство может определять процесс переходов для различных вариантов использования. См. также `AnimationNodeStateMachine.StateMachineType`.

## Константы и перечисления

<a id="entry-0f1da293d62167"></a>

### `STATE_MACHINE_TYPE_ROOT`

Значение `0` · Перечисление `StateMachineType`

Переход к началу рассматривается как воспроизведение с начального состояния. Переход к конечному состоянию рассматривается как выход из конечного автомата.

<a id="entry-e72caa6abcd818"></a>

### `STATE_MACHINE_TYPE_NESTED`

Значение `1` · Перечисление `StateMachineType`

Поиск начала рассматривается как поиск начала анимации в текущем состоянии. Переход в конечное состояние или отсутствие переходов в каждом состоянии рассматривается как выход из конечного автомата.

<a id="entry-fdcbb58961b32d"></a>

### `STATE_MACHINE_TYPE_GROUPED`

Значение `2` · Перечисление `StateMachineType`

Это сгруппированный конечный автомат, которым можно управлять из родительского конечного автомата. Он не работает независимо. Должен быть конечный автомат с `state_machine_type` `STATE_MACHINE_TYPE_ROOT` или `STATE_MACHINE_TYPE_NESTED` в родительском или предковом объекте.

## Дополнительные методы в дампе Windows

<a id="entry-31aa6b76634cc3"></a>

### `set_state_machine_type(state_machine_type: enum::AnimationNodeStateMachine.StateMachineType) → void`

[animation_node_state_machine.cpp, строка 1338](../source/scene/9176faca3ecbeb.html#f75)

Записывает значение свойства `state_machine_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0f8cf2d5a948e7"></a>

### `get_state_machine_type() → enum::AnimationNodeStateMachine.StateMachineType`

[animation_node_state_machine.cpp, строка 1345](../source/scene/9176faca3ecbeb.html#f76)

Возвращает значение свойства `state_machine_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1bef2c52fff3fb"></a>

### `set_allow_transition_to_self(enable: bool) → void`

[animation_node_state_machine.cpp, строка 1349](../source/scene/9176faca3ecbeb.html#f77)

Записывает значение свойства `allow_transition_to_self`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6d00c384df2d43"></a>

### `is_allow_transition_to_self() → bool`

[animation_node_state_machine.cpp, строка 1353](../source/scene/9176faca3ecbeb.html#f78)

Возвращает значение свойства `allow_transition_to_self`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6070861016e0ba"></a>

### `set_reset_ends(enable: bool) → void`

[animation_node_state_machine.cpp, строка 1357](../source/scene/9176faca3ecbeb.html#f79)

Записывает значение свойства `reset_ends`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0680561dadcb74"></a>

### `are_ends_reset() → bool`

[animation_node_state_machine.cpp, строка 1361](../source/scene/9176faca3ecbeb.html#f80)

Возвращает значение свойства `reset_ends`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_node_state_machine.cpp](../source/scene/9176faca3ecbeb.html)
