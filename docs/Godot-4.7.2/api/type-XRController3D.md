# XRController3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRNode3D](type-XRNode3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRController3D.xml)

Трехмерный узел, представляющий собой пространственно отслеживаемый контроллер.

Это вспомогательный 3D-узел, связанный с отслеживанием контроллеров. Он также предлагает несколько удобных проходов к состоянию кнопок и т. п. на контроллерах.
Контроллеры связаны по их ID идентификатору. Вы можете создать узлы контроллеров до того, как контроллеры станут доступны. Если в вашей игре всегда используются два контроллера (по одному для каждой руки), вы можете заранее определить контроллеры с идентификаторами 1 и 2; они станут активными, как только контроллеры будут идентифицированы. Если вы ожидаете использования дополнительных контроллеров, вы должны отреагировать на сигналы и добавить узлы XRController3D в вашу сцену.
Положение узла контроллера автоматически обновляется [XRServer](type-XRServer.md). Это делает этот узел идеальным для добавления дочерних узлов для визуализации контроллера.
Текущий [XRInterface](type-XRInterface.md) определяет имена входов. В случае OpenXR это имена действий в текущем наборе действий из карты действий OpenXR.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-94988c4607bfd5"></a>

### `get_float(name: StringName) → float`

[xr_nodes.cpp, строка 607](../source/scene/61d666374e6d43.html#f48)

Модификаторы `const`

Возвращает числовое значение для входа с заданным `name`. Используется для триггеров и датчиков захвата.
**Примечание:** Текущий [XRInterface](type-XRInterface.md) определяет `name` для каждого входа. В случае OpenXR это имена действий в текущем наборе действий.

<a id="entry-e117fdab398dc3"></a>

### `get_input(name: StringName) → Variant`

[xr_nodes.cpp, строка 599](../source/scene/61d666374e6d43.html#f47)

Модификаторы `const`

Возвращает [Variant](type-Variant.md) для ввода с заданным `name`. Это работает для любого типа ввода, вариант будет типизирован в соответствии с конфигурацией действий.
**Примечание:** Текущий [XRInterface](type-XRInterface.md) определяет `name` для каждого ввода. В случае OpenXR это имена действий в текущем наборе действий.

<a id="entry-5d97203663e30a"></a>

### `get_tracker_hand() → int`

[xr_nodes.cpp, строка 653](../source/scene/61d666374e6d43.html#f50)

Модификаторы `const`

Перечисление результата `XRPositionalTracker.TrackerHand`

Возвращает руку, держащую этот контроллер, если она известна.

<a id="entry-9c843956adf328"></a>

### `get_vector2(name: StringName) → Vector2`

[xr_nodes.cpp, строка 628](../source/scene/61d666374e6d43.html#f49)

Модификаторы `const`

Возвращает [Vector2](type-Vector2.md) для ввода с заданным `name`. Используется для thumbsticks и thumbpads, имеющихся на многих контроллерах.
**Примечание:** Текущий [XRInterface](type-XRInterface.md) определяет `name` для каждого ввода. В случае OpenXR это имена действий в текущем наборе действий.

<a id="entry-616508c873a834"></a>

### `is_button_pressed(name: StringName) → bool`

[xr_nodes.cpp, строка 589](../source/scene/61d666374e6d43.html#f46)

Модификаторы `const`

Возвращает `true`, если нажата кнопка с заданным `name`.
**Примечание:** Текущий [XRInterface](type-XRInterface.md) определяет `name` для каждого входа. В случае OpenXR это имена действий в текущем наборе действий.

## Сигналы

<a id="entry-1c1b1c8492fa4d"></a>

### `button_pressed(action_name: String)`

Издается при нажатии кнопки на этом контроллере.

<a id="entry-1ffd095c2eddf7"></a>

### `button_released(action_name: String)`

Издается при отпускании кнопки на этом контроллере.

<a id="entry-6b0c1bb76fc919"></a>

### `input_float_changed(action_name: String, value: float)`

Генерируется, когда триггер или аналогичный вход на этом контроллере изменяют значение.

<a id="entry-f761560914779b"></a>

### `input_vector2_changed(action_name: String, value: Vector2)`

Издается при перемещении мини-джойстика или панели большого пальца на этом контроллере.

<a id="entry-ddab0922c0468d"></a>

### `profile_changed(role: String)`

Выдается при изменении профиля взаимодействия на этом контроллере.

## Реализация в исходниках

- [scene/3d/xr/xr_nodes.cpp](../source/scene/61d666374e6d43.html)
