# InputEvent

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEvent.xml)

Абстрактный базовый класс для событий ввода.

Абстрактный базовый класс всех типов событий ввода. См. `Node._input`.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)
- [Viewport and canvas transforms](../manual/tutorials/2d/2d_transforms.html)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Методы

<a id="entry-547f7bcd760c52"></a>

### `accumulate(with_event: InputEvent) → bool`

[input_event.h, строка 92](../source/core/a202bf85a65f84.html#f0)

Возвращает `true`, если данное событие ввода и это событие ввода можно сложить (только для событий типа [InputEventMouseMotion](type-InputEventMouseMotion.md)).
Будут скопированы позиция данного события ввода, глобальная позиция и скорость. Результирующий `relative` является суммой обоих событий. Модификаторы обоих событий должны быть идентичными.

<a id="entry-a19ce8c8d84db6"></a>

### `as_text() → String`

Модификаторы `const`

Возвращает [String](type-String.md)-представление события.

<a id="entry-7ed771757a8fc2"></a>

### `get_action_strength(action: StringName, exact_match: bool = false) → float`

[input_event.cpp, строка 66](../source/core/bd2f150d9c6b41.html#f5)

Модификаторы `const`

Возвращает значение от 0,0 до 1,0 в зависимости от состояния заданных действий. Полезно для получения значения событий типа [InputEventJoypadMotion](type-InputEventJoypadMotion.md).
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

<a id="entry-9b4b7b7ab68cac"></a>

### `is_action(action: StringName, exact_match: bool = false) → bool`

[input_event.cpp, строка 50](../source/core/bd2f150d9c6b41.html#f2)

Модификаторы `const`

Возвращает `true`, если это событие ввода соответствует предопределенному действию любого типа.
Если `exact_match` равно `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

<a id="entry-d89cedeedb13f9"></a>

### `is_action_pressed(action: StringName, allow_echo: bool = false, exact_match: bool = false) → bool`

[input_event.cpp, строка 54](../source/core/bd2f150d9c6b41.html#f3)

Модификаторы `const`

Возвращает `true`, если заданное действие соответствует данному событию и нажимается (и не является событием echo для событий [InputEventKey](type-InputEventKey.md), если только `allow_echo` не равен `true`). Не применимо для событий типа [InputEventMouseMotion](type-InputEventMouseMotion.md) или [InputEventScreenDrag](type-InputEventScreenDrag.md).
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).
**Примечание:** Из-за эффекта «фантомного нажатия» клавиатуры `is_action_pressed` может возвращать `false`, даже если нажата одна из клавиш действия. Для получения дополнительной информации см. [Примеры ввода](../manual/tutorials/inputs/input_examples.html#keyboard-events) в документации.

<a id="entry-26a57dfe68f14a"></a>

### `is_action_released(action: StringName, exact_match: bool = false) → bool`

[input_event.cpp, строка 60](../source/core/bd2f150d9c6b41.html#f4)

Модификаторы `const`

Возвращает `true`, если заданное действие соответствует данному событию и отпущено (т.е. не нажато). Не применимо к событиям типа [InputEventMouseMotion](type-InputEventMouseMotion.md) или [InputEventScreenDrag](type-InputEventScreenDrag.md).
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

<a id="entry-afb23454fce969"></a>

### `is_action_type() → bool`

[input_event.cpp, строка 106](../source/core/bd2f150d9c6b41.html#f14)

Модификаторы `const`

Возвращает `true`, если тип этого события ввода можно назначить действию ввода: [InputEventKey](type-InputEventKey.md), [InputEventMouseButton](type-InputEventMouseButton.md), [InputEventJoypadButton](type-InputEventJoypadButton.md), [InputEventJoypadMotion](type-InputEventJoypadMotion.md), [InputEventAction](type-InputEventAction.md). Возвращает `false` для всех остальных типов событий ввода.

<a id="entry-b0d9bb75ce93cc"></a>

### `is_canceled() → bool`

[input_event.cpp, строка 78](../source/core/bd2f150d9c6b41.html#f7)

Модификаторы `const`

Возвращает `true`, если это событие ввода было отменено.

<a id="entry-bc4e3fdd885595"></a>

### `is_echo() → bool`

[input_event.cpp, строка 90](../source/core/bd2f150d9c6b41.html#f10)

Модификаторы `const` · keywords `is_repeat`

Возвращает `true`, если это событие ввода является событием эха (только для событий типа [InputEventKey](type-InputEventKey.md)). Событие эха — это повторяющееся событие клавиши, отправляемое, когда пользователь удерживает клавишу. Любой другой тип события возвращает `false`.
**Примечание:** Скорость отправки событий эха обычно составляет около 20 событий в секунду (после удержания клавиши примерно полсекунды). Однако пользователь может изменить задержку/скорость повтора клавиши или полностью отключить ее в настройках операционной системы. Чтобы убедиться, что ваш проект работает правильно во всех конфигурациях, не предполагайте, что у пользователя есть определенная конфигурация повтора клавиши в поведении вашего проекта.

<a id="entry-4005bb0dc99414"></a>

### `is_match(event: InputEvent, exact_match: bool = true) → bool`

[input_event.cpp, строка 102](../source/core/bd2f150d9c6b41.html#f13)

Модификаторы `const`

Возвращает `true`, если указанный параметр `event` соответствует данному событию. Действительно только для событий действия, включая события клавиши ([InputEventKey](type-InputEventKey.md)), кнопки ([InputEventMouseButton](type-InputEventMouseButton.md) или [InputEventJoypadButton](type-InputEventJoypadButton.md)), оси [InputEventJoypadMotion](type-InputEventJoypadMotion.md) и действия ([InputEventAction](type-InputEventAction.md)).
Если `exact_match` равен `false`, проверка игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).
**Примечание:** Этот метод учитывает только конфигурацию события (например, клавишу клавиатуры или ось джойстика), а не информацию о состоянии, такую как `is_pressed`, `is_released`, `is_echo` или `is_canceled`.

<a id="entry-88f27be8838ba7"></a>

### `is_pressed() → bool`

[input_event.cpp, строка 82](../source/core/bd2f150d9c6b41.html#f8)

Модификаторы `const`

Возвращает `true`, если нажато это событие ввода. Неактуально для событий типа [InputEventMouseMotion](type-InputEventMouseMotion.md) или [InputEventScreenDrag](type-InputEventScreenDrag.md).
**Примечание:** Из-за фантомного нажатия клавиатуры `is_pressed` может возвращать `false`, даже если нажата одна из клавиш действия. Для получения дополнительной информации см. [Примеры ввода](../manual/tutorials/inputs/input_examples.html#keyboard-events) в документации.

<a id="entry-9613a06e4d740e"></a>

### `is_released() → bool`

[input_event.cpp, строка 86](../source/core/bd2f150d9c6b41.html#f9)

Модификаторы `const`

Возвращает `true`, если это событие ввода отпущено. Не имеет значения для событий типа [InputEventMouseMotion](type-InputEventMouseMotion.md) или [InputEventScreenDrag](type-InputEventScreenDrag.md).

<a id="entry-24ba2425b82ea5"></a>

### `xformed_by(xform: Transform2D, local_ofs: Vector2 = Vector2(0, 0)) → InputEvent`

[input_event.cpp, строка 94](../source/core/bd2f150d9c6b41.html#f11)

Модификаторы `const`

Возвращает копию указанного события ввода, смещенного на `local_ofs` и преобразованного на `xform`. Относится к событиям типа [InputEventMouseButton](type-InputEventMouseButton.md), [InputEventMouseMotion](type-InputEventMouseMotion.md), [InputEventScreenTouch](type-InputEventScreenTouch.md), [InputEventScreenDrag](type-InputEventScreenDrag.md), [InputEventMagnifyGesture](type-InputEventMagnifyGesture.md) и [InputEventPanGesture](type-InputEventPanGesture.md).

## Свойства

<a id="entry-0f11ed4fe2bd3d"></a>

### `device`

Тип `int` · Запись `set_device` · Чтение `get_device` · По умолчанию `0`

Идентификатор устройства события.
**Примечание:** `device` может быть отрицательным для особых случаев использования, которые не относятся к устройствам, физически присутствующим в системе. См. `DEVICE_ID_EMULATION`.

## Константы и перечисления

<a id="entry-d8d26ea8b8bda5"></a>

### `DEVICE_ID_EMULATION`

Значение `-1`

Идентификатор устройства, используемый для эмулированного ввода мыши с сенсорного экрана или для эмулированного сенсорного ввода с мыши. Это может использоваться для различения эмулированного ввода мыши от физического ввода мыши или эмулированного сенсорного ввода от физического сенсорного ввода.

<a id="entry-a6edaaac708635"></a>

### `DEVICE_ID_KEYBOARD`

Значение `16`

ID Идентификатор устройства, используемый для ввода с клавиатуры. Он позволяет отличать события ввода с клавиатуры от событий ввода с геймпада.

<a id="entry-3945d2165457c7"></a>

### `DEVICE_ID_MOUSE`

Значение `32`

ID Идентификатор устройства, используемый для ввода данных с мыши. Он позволяет отличать события ввода с мыши от событий ввода с геймпада.

## Дополнительные методы в дампе Windows

<a id="entry-9ba9f997bbc54a"></a>

### `set_device(device: int) → void`

[input_event.cpp, строка 41](../source/core/bd2f150d9c6b41.html#f0)

Записывает значение свойства `device`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85296dc9282efa"></a>

### `get_device() → int`

[input_event.cpp, строка 46](../source/core/bd2f150d9c6b41.html#f1)

Возвращает значение свойства `device`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
