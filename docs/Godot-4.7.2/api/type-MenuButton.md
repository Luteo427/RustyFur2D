# MenuButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Button](type-Button.md) → [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MenuButton.xml)

Кнопка, при нажатии на которую открывается [PopupMenu](type-PopupMenu.md).

Кнопка, которая при нажатии вызывает [PopupMenu](type-PopupMenu.md). Чтобы создать новые элементы внутри этого [PopupMenu](type-PopupMenu.md), используйте `get_popup().add_item("My Item Name")`. Вы также можете создавать их напрямую из инспектора редактора Godot.
См. также [BaseButton](type-BaseButton.md), который содержит общие свойства и методы, связанные с этим узлом.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0b23c97e7b4bc9"></a>

### `get_popup() → PopupMenu`

[menu_button.cpp, строка 77](../source/scene/471749a816ffaf.html#f3)

Модификаторы `const`

Возвращает [PopupMenu](type-PopupMenu.md), содержащийся в этой кнопке.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `Window.visible`.

<a id="entry-02913e8c4e19f0"></a>

### `set_disable_shortcuts(disabled: bool) → void`

[menu_button.cpp, строка 230](../source/scene/471749a816ffaf.html#f13)

Если `true`, сочетания клавиш отключены и не могут использоваться для активации кнопки.

<a id="entry-9997b6c3124579"></a>

### `show_popup() → void`

[menu_button.cpp, строка 81](../source/scene/471749a816ffaf.html#f4)

Настраивает положение и размер всплывающего окна для [MenuButton](type-MenuButton.md), затем показывает [PopupMenu](type-PopupMenu.md). Предпочтительнее использовать этот метод, чем `get_popup().popup()`.

## Свойства

<a id="entry-55a38f6a3e6567"></a>

### `action_mode`

Тип `int` · Запись `set_action_mode` · Чтение `get_action_mode` · Переопределяет `BaseButton` · Перечисление `BaseButton.ActionMode` · По умолчанию `0`

Свойство унаследовано от [BaseButton](type-BaseButton.md). Здесь приведено значение для MenuButton.

Определяет, когда кнопка считается нажатой.

<a id="entry-e3cf2743fa2bc3"></a>

### `flat`

Тип `bool` · Запись `set_flat` · Чтение `is_flat` · Переопределяет `Button` · По умолчанию `true`

Свойство унаследовано от [Button](type-Button.md). Здесь приведено значение для MenuButton.

На плоских кнопках не отображается оформление.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `3`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для MenuButton.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-dd0d6e68f20b91"></a>

### `item_count`

Тип `int` · Запись `set_item_count` · Чтение `get_item_count` · По умолчанию `0`

Количество элементов в списке на данный момент.

<a id="entry-aa56108d7e5671"></a>

### `popup/item_{index}/checkable`

Тип `int` · По умолчанию `0`

Тип элемента, который можно проверить (Включить/Выключить), находится по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-564e62c6413a3d"></a>

### `popup/item_{index}/checked`

Тип `bool` · По умолчанию `false`

Если `true`, включается/выключается элемент по `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-ad9240c7b2313d"></a>

### `popup/item_{index}/disabled`

Тип `bool` · По умолчанию `false`

Если `true`, элемент по `index` отключен.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-3b5877360ec616"></a>

### `popup/item_{index}/icon`

Тип `Texture2D`

Значок элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-9d8383037a15b7"></a>

### `popup/item_{index}/id`

Тип `int` · По умолчанию `0`

ID Идентификатор элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. item_count - 1`.

<a id="entry-0454d1009c1f4b"></a>

### `popup/item_{index}/separator`

Тип `bool` · По умолчанию `false`

Если `true`, то элемент по адресу `index` является разделителем.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-d0566769b0b2ea"></a>

### `popup/item_{index}/text`

Тип `String` · По умолчанию `""`

Текст элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-3c11a6035144c0"></a>

### `switch_on_hover`

Тип `bool` · Запись `set_switch_on_hover` · Чтение `is_switch_on_hover` · По умолчанию `false`

Если `true`, то при наведении курсора на другой элемент [MenuButton](type-MenuButton.md) в том же родительском элементе, у которого также включен `switch_on_hover`, текущий элемент [MenuButton](type-MenuButton.md) будет закрыт, а другой открыт.

<a id="entry-b3b9638efa3408"></a>

### `toggle_mode`

Тип `bool` · Запись `set_toggle_mode` · Чтение `is_toggle_mode` · Переопределяет `BaseButton` · По умолчанию `true`

Свойство унаследовано от [BaseButton](type-BaseButton.md). Здесь приведено значение для MenuButton.

Если `true`, кнопка находится в режиме переключения. Заставляет кнопку переключать состояние между нажатым и ненажатым каждый раз, когда нажимается ее область.

## Сигналы

<a id="entry-d9c8ec2e3604e9"></a>

### `about_to_popup()`

Генерируется, когда [PopupMenu](type-PopupMenu.md) этой MenuButton готовится к отображению.

## Дополнительные методы в дампе Windows

<a id="entry-07a42519b0240c"></a>

### `set_switch_on_hover(enable: bool) → void`

[menu_button.cpp, строка 120](../source/scene/471749a816ffaf.html#f5)

Записывает значение свойства `switch_on_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9e9bb006638b8"></a>

### `is_switch_on_hover() → bool`

[menu_button.cpp, строка 124](../source/scene/471749a816ffaf.html#f6)

Возвращает значение свойства `switch_on_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cab243f85c2bbd"></a>

### `set_item_count(count: int) → void`

[menu_button.cpp, строка 128](../source/scene/471749a816ffaf.html#f7)

Записывает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfd3dc5be0c778"></a>

### `get_item_count() → int`

[menu_button.cpp, строка 139](../source/scene/471749a816ffaf.html#f8)

Возвращает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/menu_button.cpp](../source/scene/471749a816ffaf.html)
- [scene/gui/menu_button.h](../source/scene/58ef63a169150d.html)
