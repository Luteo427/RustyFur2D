# InputEventAction

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventAction.xml)

Тип входного события для действий.

Содержит общее действие, которое может быть направлено из нескольких типов входов. Действия и их события можно задать на вкладке **Input Map** в **Project > Project Settings** или с помощью класса [InputMap](type-InputMap.md).
**Примечание:** В отличие от других подклассов [InputEvent](type-InputEvent.md), которые сопоставляются с уникальными физическими событиями, этот виртуальный не выдается движком. Этот класс полезен для ручной отправки действий с помощью `Input.parse_input_event`, которые затем принимаются в `Node._input`. Чтобы проверить, соответствует ли физическое событие действию из Input Map, используйте `InputEvent.is_action` и `InputEvent.is_action_pressed`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent: Actions](../manual/tutorials/inputs/inputevent.html#actions)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Свойства

<a id="entry-4629071ee431bc"></a>

### `action`

Тип `StringName` · Запись `set_action` · Чтение `get_action` · По умолчанию `&""`

Имя действия. Обычно это название существующего действия в [Inputmap], которое вы хотите, чтобы это пользовательское событие соответствовало.

<a id="entry-edb6ecf403d86b"></a>

### `event_index`

Тип `int` · Запись `set_event_index` · Чтение `get_event_index` · По умолчанию `-1`

Реальный индекс события в действии, которому соответствует это событие (из событий, определенных для этого действия в [InputMap](type-InputMap.md)). Если `-1`, будет использоваться уникальный идентификатор, и действия, нажатые с этим идентификатором, необходимо будет отпустить с помощью другого [InputEventAction](type-InputEventAction.md).

<a id="entry-f689db92680c6c"></a>

### `pressed`

Тип `bool` · Запись `set_pressed` · Чтение `is_pressed` · По умолчанию `false`

Если `true`, состояние действия нажато. Если `false`, состояние действия отпущено.

<a id="entry-76beacb696e65b"></a>

### `strength`

Тип `float` · Запись `set_strength` · Чтение `get_strength` · По умолчанию `1.0`

Сила действия от 0 до 1. Это значение считается равным 0, если нажатие равно `false`. Сила события позволяет имитировать события движения аналогового джойстика, указывая, насколько сильно ось джойстика сгибается или нажимается.

## Дополнительные методы в дампе Windows

<a id="entry-928ba179b738da"></a>

### `set_action(action: StringName) → void`

[input_event.cpp, строка 1596](../source/core/bd2f150d9c6b41.html#f160)

Записывает значение свойства `action`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e93dd37509b77"></a>

### `get_action() → StringName`

[input_event.cpp, строка 1600](../source/core/bd2f150d9c6b41.html#f161)

Возвращает значение свойства `action`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ccc02c538a989"></a>

### `set_pressed(pressed: bool) → void`

[input_event.cpp, строка 1604](../source/core/bd2f150d9c6b41.html#f162)

Записывает значение свойства `pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98d568777dd846"></a>

### `set_strength(strength: float) → void`

[input_event.cpp, строка 1608](../source/core/bd2f150d9c6b41.html#f163)

Записывает значение свойства `strength`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47dbafe4245477"></a>

### `get_strength() → float`

[input_event.cpp, строка 1612](../source/core/bd2f150d9c6b41.html#f164)

Возвращает значение свойства `strength`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5d62f056b95d10"></a>

### `set_event_index(index: int) → void`

[input_event.cpp, строка 1616](../source/core/bd2f150d9c6b41.html#f165)

Записывает значение свойства `event_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92e49d7d4aad68"></a>

### `get_event_index() → int`

[input_event.cpp, строка 1620](../source/core/bd2f150d9c6b41.html#f166)

Возвращает значение свойства `event_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
