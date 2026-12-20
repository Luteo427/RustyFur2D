# AnimationNode

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNode.xml)

Базовый класс для узлов [AnimationTree](type-AnimationTree.md). Не относится к узлам сцены.

Базовый ресурс для узлов [AnimationTree](type-AnimationTree.md). Обычно он не используется напрямую, но вы можете создавать собственные узлы с помощью собственных формул смешивания.
Наследуйте его при создании узлов анимации, в основном для использования в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md), в противном случае вместо него следует использовать [AnimationRootNode](type-AnimationRootNode.md).
Вы можете получить доступ к информации о времени как к параметру только для чтения, который обрабатывается и сохраняется в предыдущем кадре для всех узлов, кроме [AnimationNodeOutput](type-AnimationNodeOutput.md).
**Примечание:** Если в [AnimationNode](type-AnimationNode.md) существует несколько входов, то приоритет информации о времени зависит от типа [AnimationNode](type-AnimationNode.md).


```
var current_length = $AnimationTree["parameters/AnimationNodeName/current_length"]
var current_position = $AnimationTree["parameters/AnimationNodeName/current_position"]
var current_delta = $AnimationTree["parameters/AnimationNodeName/current_delta"]
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Методы

<a id="entry-83c30f4a6adb07"></a>

### `_get_caption() → String`

Модификаторы `virtual const`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод, чтобы переопределить текстовую подпись для этого узла анимации.

<a id="entry-9872e971be0cef"></a>

### `_get_child_by_name(name: StringName) → AnimationNode`

Модификаторы `virtual const`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод для возврата дочернего узла анимации по его `name`.

<a id="entry-99dfe378fe3277"></a>

### `_get_child_nodes() → Dictionary`

Модификаторы `virtual const`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод для возврата всех дочерних узлов анимации в порядке словаря `name: node`.

<a id="entry-d445a9d02e9c23"></a>

### `_get_parameter_default_value(parameter: StringName) → Variant`

Модификаторы `virtual const`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод для возврата значения по умолчанию параметра `parameter`. Параметры — это настраиваемая локальная память, используемая для ваших узлов анимации, учитывая, что ресурс может быть повторно использован в нескольких деревьях.

<a id="entry-8b11d18624de5e"></a>

### `_get_parameter_list() → Array`

Модификаторы `virtual const`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод для возврата списка свойств этого узла анимации. Параметры — это настраиваемая локальная память, используемая для ваших узлов анимации, учитывая, что ресурс может быть повторно использован в нескольких деревьях. Формат аналогичен `Object.get_property_list`.

<a id="entry-a7858905a50c90"></a>

### `_has_filter() → bool`

Модификаторы `virtual const`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод, чтобы узнать, должен ли редактор смешанного дерева отображать редактирование фильтра на этом узле анимации.

<a id="entry-a83ec830204df0"></a>

### `_is_parameter_read_only(parameter: StringName) → bool`

Модификаторы `virtual const`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод, чтобы вернуть, является ли параметр `parameter` доступным только для чтения. Параметры — это настраиваемая локальная память, используемая для ваших узлов анимации, учитывая, что ресурс может быть повторно использован в нескольких деревьях.

<a id="entry-dbc4949c200bb7"></a>

### `_process(time: float, seek: bool, is_external_seeking: bool, test_only: bool) → float`

[animation_tree.cpp, строка 347](../source/scene/47d98bbc16960a.html#f21)

Модификаторы `virtual`

При наследовании от [AnimationRootNode](type-AnimationRootNode.md) реализуйте этот виртуальный метод для запуска некоторого кода при обработке этого узла анимации. Параметр `time` является относительной дельтой, если только `seek` не является `true`, в этом случае он является абсолютным.
Здесь вызовите функции `blend_input`, `blend_node` или `blend_animation`. Вы также можете использовать `get_parameter` и `set_parameter` для изменения локальной памяти.
Эта функция должна возвращать дельту.

**deprecated** В настоящее время это в основном бесполезно, поскольку не хватает многих API для расширения AnimationNode с помощью GDScript. Планируется, что в будущем будет предоставлен более гибкий API с использованием структур.

<a id="entry-80d0c73bad10c8"></a>

### `add_input(name: String) → bool`

[animation_tree.cpp, строка 275](../source/scene/47d98bbc16960a.html#f14)

Добавляет вход в узел анимации. Это полезно только для узлов анимации, созданных для использования в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Если добавление не удается, возвращает `false`.

<a id="entry-3dfabb47466ddd"></a>

### `blend_animation(animation: StringName, time: float, delta: float, seeked: bool, is_external_seeking: bool, blend: float, looped_flag: int = 0) → void`

[animation_tree.cpp, строка 105](../source/scene/47d98bbc16960a.html#f6)

Аргумент `looped_flag` · Перечисление `Animation.LoopedFlag`

Смешивает анимацию по величине `blend` (имя должно быть допустимым в связанном [AnimationPlayer](type-AnimationPlayer.md)). Могут быть переданы `time` и `delta`, а также произошло ли `seeked`.
`looped_flag` используется внутренней обработкой сразу после цикла.

<a id="entry-de49cbe985cfb8"></a>

### `blend_input(input_index: int, time: float, seek: bool, is_external_seeking: bool, blend: float, filter: int = 0, sync: bool = true, test_only: bool = false) → float`

[animation_tree.cpp, строка 139](../source/scene/47d98bbc16960a.html#f10)

Аргумент `filter` · Перечисление `AnimationNode.FilterAction`

Смешивает входные данные. Это полезно только для узлов анимации, созданных для [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Параметр `time` является относительной дельтой, если только `seek` не является `true`, в этом случае он является абсолютным. Режим фильтра может быть передан опционально.

<a id="entry-e6fb1858e7726b"></a>

### `blend_node(name: StringName, node: AnimationNode, time: float, seek: bool, is_external_seeking: bool, blend: float, filter: int = 0, sync: bool = true, test_only: bool = false) → float`

[animation_tree.cpp, строка 166](../source/scene/47d98bbc16960a.html#f11)

Аргумент `filter` · Перечисление `AnimationNode.FilterAction`

Смешайте другой узел анимации (в случае, если этот узел анимации содержит дочерние узлы анимации). Эта функция полезна только если вы наследуете от [AnimationRootNode](type-AnimationRootNode.md), в противном случае редакторы не будут отображать ваш узел анимации для добавления.

<a id="entry-1d25307c853fa7"></a>

### `find_input(name: String) → int`

[animation_tree.cpp, строка 309](../source/scene/47d98bbc16960a.html#f19)

Модификаторы `const`

Возвращает входной индекс, который соответствует `name`. Если не найден, возвращает `-1`.

<a id="entry-1d53719f3f0946"></a>

### `get_input_count() → int`

[animation_tree.cpp, строка 305](../source/scene/47d98bbc16960a.html#f18)

Модификаторы `const`

Количество входов в этом узле анимации, полезно только для узлов анимации, которые входят в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

<a id="entry-52c13ec11f516a"></a>

### `get_input_name(input: int) → String`

[animation_tree.cpp, строка 300](../source/scene/47d98bbc16960a.html#f17)

Модификаторы `const`

Получает имя ввода по индексу.

<a id="entry-0e6580ddc3ba5c"></a>

### `get_parameter(name: StringName) → Variant`

Модификаторы `const`

Получает значение параметра. Параметры — это настраиваемая локальная память, используемая для ваших узлов анимации, учитывая, что ресурс может быть повторно использован в нескольких деревьях.

<a id="entry-eeb689499f9b09"></a>

### `get_processing_animation_tree_instance_id() → int`

[animation_tree.cpp, строка 389](../source/scene/47d98bbc16960a.html#f28)

Модификаторы `const`

Возвращает идентификатор объекта [AnimationTree](type-AnimationTree.md), которому принадлежит этот узел.
**Примечание:** Этот метод следует вызывать только из метода `AnimationNodeExtension._process_animation_node`, в противном случае он вернет недействительный идентификатор.

<a id="entry-bb4cca7c4353b9"></a>

### `is_path_filtered(path: NodePath) → bool`

[animation_tree.cpp, строка 399](../source/scene/47d98bbc16960a.html#f30)

Модификаторы `const`

Возвращает `true`, если указанный путь отфильтрован.

<a id="entry-f59aaff18cbb46"></a>

### `is_process_testing() → bool`

[animation_tree.cpp, строка 394](../source/scene/47d98bbc16960a.html#f29)

Модификаторы `const`

Возвращает `true`, если этот узел анимации обрабатывается в тестовом режиме.

<a id="entry-79f715e6eae1e1"></a>

### `remove_input(index: int) → void`

[animation_tree.cpp, строка 286](../source/scene/47d98bbc16960a.html#f15)

Удаляет вход, вызывать только когда неактивен.

<a id="entry-83afc63f4f321d"></a>

### `set_filter_path(path: NodePath, enable: bool) → void`

[animation_tree.cpp, строка 355](../source/scene/47d98bbc16960a.html#f22)

Добавляет или удаляет путь для фильтра.

<a id="entry-fdb35edb6da5b9"></a>

### `set_input_name(input: int, name: String) → bool`

[animation_tree.cpp, строка 292](../source/scene/47d98bbc16960a.html#f16)

Устанавливает имя входа по указанному индексу `input`. Если настройка не удалась, возвращает `false`.

<a id="entry-eac09586d6ab65"></a>

### `set_parameter(name: StringName, value: Variant) → void`

Устанавливает пользовательский параметр. Они используются как локальная память, поскольку ресурсы могут повторно использоваться по всему дереву или сценам.

## Свойства

<a id="entry-3f9609b31006dc"></a>

### `filter_enabled`

Тип `bool` · Запись `set_filter_enabled` · Чтение `is_filter_enabled`

Если `true`, фильтрация включена.

## Сигналы

<a id="entry-7864870cbbdc95"></a>

### `animation_node_removed(object_id: int, node_name: String)`

Выдается узлами, которые наследуют этот класс и имеют внутреннее дерево, когда один из их узлов анимации удаляется. Узлы анимации, которые выдают этот сигнал – [AnimationNodeBlendSpace1D](type-AnimationNodeBlendSpace1D.md), [AnimationNodeBlendSpace2D](type-AnimationNodeBlendSpace2D.md), [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md) и [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

<a id="entry-e14c0217708a44"></a>

### `animation_node_renamed(object_id: int, old_name: String, new_name: String)`

Выпускается узлами, которые наследуют этот класс и имеют внутреннее дерево, когда изменяется одно из имен их узлов анимации. Узлы анимации, которые выдают этот сигнал – [AnimationNodeBlendSpace1D](type-AnimationNodeBlendSpace1D.md), [AnimationNodeBlendSpace2D](type-AnimationNodeBlendSpace2D.md), [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md) и [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

<a id="entry-4d6592404e7440"></a>

### `node_updated(object_id: int)`

Испускается [AnimationNodeAnimation](type-AnimationNodeAnimation.md) при изменении ресурса `AnimationNodeAnimation.animation` или [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md) при изменении его соединений.

**experimental** 

<a id="entry-df6776b233c582"></a>

### `tree_changed()`

Выпускается узлами, которые наследуют этот класс и имеют внутреннее дерево, когда один из их узлов анимации изменяется. Узлы анимации, которые выдают этот сигнал – [AnimationNodeBlendSpace1D](type-AnimationNodeBlendSpace1D.md), [AnimationNodeBlendSpace2D](type-AnimationNodeBlendSpace2D.md), [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md), [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md) и [AnimationNodeTransition](type-AnimationNodeTransition.md).

## Константы и перечисления

<a id="entry-b6d3068c95f51f"></a>

### `FILTER_IGNORE`

Значение `0` · Перечисление `FilterAction`

Не использовать фильтрацию.

<a id="entry-d019d5d9c553ee"></a>

### `FILTER_PASS`

Значение `1` · Перечисление `FilterAction`

Пути, соответствующие фильтру, будут пропущены.

<a id="entry-16b650b887ac90"></a>

### `FILTER_STOP`

Значение `2` · Перечисление `FilterAction`

Пути, соответствующие фильтру, будут отброшены.

<a id="entry-33e29dd8c145b6"></a>

### `FILTER_BLEND`

Значение `3` · Перечисление `FilterAction`

Пути, соответствующие фильтру, будут смешаны (по значению смешивания).

## Дополнительные методы в дампе Windows

<a id="entry-12b24a305919cd"></a>

### `set_filter_enabled(enable: bool) → void`

[animation_tree.cpp, строка 365](../source/scene/47d98bbc16960a.html#f23)

Записывает значение свойства `filter_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-17deb2409ce0ff"></a>

### `is_filter_enabled() → bool`

[animation_tree.cpp, строка 370](../source/scene/47d98bbc16960a.html#f24)

Возвращает значение свойства `filter_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/animation/animation_tree.cpp](../source/scene/47d98bbc16960a.html)
- [scene/animation/animation_tree.h](../source/scene/5d2b25bb214a34.html)
