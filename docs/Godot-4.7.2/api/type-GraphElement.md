# GraphElement

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GraphElement.xml)

Контейнер, представляющий собой базовый элемент, который можно поместить внутрь элемента управления [GraphEdit](type-GraphEdit.md).

[GraphElement](type-GraphElement.md) позволяет создавать пользовательские элементы для графика [GraphEdit](type-GraphEdit.md). По умолчанию такие элементы можно выбирать, изменять их размер и положение, но их нельзя соединять. Для элемента графика, который допускает соединения, см. [GraphNode](type-GraphNode.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-e117ff3453f5c4"></a>

### `draggable`

Тип `bool` · Запись `set_draggable` · Чтение `is_draggable` · По умолчанию `true`

Если `true`, пользователь может перетаскивать GraphElement.

<a id="entry-a455eac4b70f2b"></a>

### `position_offset`

Тип `Vector2` · Запись `set_position_offset` · Чтение `get_position_offset` · По умолчанию `Vector2(0, 0)`

Смещение GraphElement относительно смещения прокрутки [GraphEdit](type-GraphEdit.md).

<a id="entry-4b699cc3bc9670"></a>

### `resizable`

Тип `bool` · Запись `set_resizable` · Чтение `is_resizable` · По умолчанию `false`

Если `true`, пользователь может изменить размер GraphElement.
**Примечание:** Перетаскивание ручки выдаст только сигналы `resize_request` и `resize_end`, размер GraphElement необходимо изменить вручную.

<a id="entry-8f9c1cc7a2384b"></a>

### `scaling_menus`

Тип `bool` · Запись `set_scaling_menus` · Чтение `is_scaling_menus` · По умолчанию `false`

Если `true`, то [PopupMenu](type-PopupMenu.md), являющиеся потомками GraphElement, масштабируются в соответствии с масштабом [GraphEdit](type-GraphEdit.md).

<a id="entry-12eeecdfe56244"></a>

### `selectable`

Тип `bool` · Запись `set_selectable` · Чтение `is_selectable` · По умолчанию `true`

Если `true`, пользователь может выбрать GraphElement.

<a id="entry-44be78a478a4f4"></a>

### `selected`

Тип `bool` · Запись `set_selected` · Чтение `is_selected` · По умолчанию `false`

Если `true`, выбирается GraphElement.

## Элементы темы

<a id="entry-863834ef86d305"></a>

### `resizer`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для изменения размера, виден, когда включен параметр `resizable`.

## Сигналы

<a id="entry-67c566ce309b5f"></a>

### `delete_request()`

Выдается при запросе удаления GraphElement.

<a id="entry-a807588e44ed0b"></a>

### `dragged(from: Vector2, to: Vector2)`

Вызывается при перетаскивании GraphElement.

<a id="entry-b72eddf93ff4d0"></a>

### `node_deselected()`

Вызывается при отмене выбора GraphElement.

<a id="entry-cccf3a915a9caf"></a>

### `node_selected()`

Вызывается при выборе GraphElement.

<a id="entry-0b0771bb365202"></a>

### `position_offset_changed()`

Вызывается при перемещении GraphElement.

<a id="entry-bc367b83e4881f"></a>

### `raise_request()`

Выдается при запросе отображения GraphElement поверх других. Происходит при фокусировке (щелчке) на GraphElement.

<a id="entry-605ab00e0fb7dc"></a>

### `resize_end(new_size: Vector2)`

Вызывается при отпускании кнопки мыши после перетаскивания маркера изменения размера (см. `resizable`).

<a id="entry-fc103c42f11c7d"></a>

### `resize_request(new_size: Vector2)`

Выдается при запросе изменения размера GraphElement. Происходит при перетаскивании ручки изменения размера (см. `resizable`).

## Дополнительные методы в дампе Windows

<a id="entry-81f80f83bee36c"></a>

### `set_resizable(resizable: bool) → void`

[graph_element.cpp, строка 187](../source/scene/a0bb35a05e003a.html#f12)

Записывает значение свойства `resizable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e25303a5d6a2d"></a>

### `is_resizable() → bool`

[graph_element.cpp, строка 195](../source/scene/a0bb35a05e003a.html#f13)

Возвращает значение свойства `resizable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3adfcff71fd4d7"></a>

### `set_draggable(draggable: bool) → void`

[graph_element.cpp, строка 199](../source/scene/a0bb35a05e003a.html#f14)

Записывает значение свойства `draggable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c3db7df0666774"></a>

### `is_draggable() → bool`

[graph_element.cpp, строка 203](../source/scene/a0bb35a05e003a.html#f15)

Возвращает значение свойства `draggable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e7f3b612e66b84"></a>

### `set_selectable(selectable: bool) → void`

[graph_element.cpp, строка 207](../source/scene/a0bb35a05e003a.html#f16)

Записывает значение свойства `selectable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff39a14ef4b394"></a>

### `is_selectable() → bool`

[graph_element.cpp, строка 214](../source/scene/a0bb35a05e003a.html#f17)

Возвращает значение свойства `selectable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8296ba9f675f2f"></a>

### `set_selected(selected: bool) → void`

[graph_element.cpp, строка 118](../source/scene/a0bb35a05e003a.html#f7)

Записывает значение свойства `selected`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0775f0422dc567"></a>

### `is_selected() → bool`

[graph_element.cpp, строка 127](../source/scene/a0bb35a05e003a.html#f8)

Возвращает значение свойства `selected`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-783bf795c13608"></a>

### `set_scaling_menus(scaling_menus: bool) → void`

[graph_element.cpp, строка 218](../source/scene/a0bb35a05e003a.html#f18)

Записывает значение свойства `scaling_menus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40691054eb9814"></a>

### `is_scaling_menus() → bool`

[graph_element.cpp, строка 222](../source/scene/a0bb35a05e003a.html#f19)

Возвращает значение свойства `scaling_menus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-14dcea2b794a45"></a>

### `set_position_offset(offset: Vector2) → void`

[graph_element.cpp, строка 104](../source/scene/a0bb35a05e003a.html#f5)

Записывает значение свойства `position_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-540562fc09037a"></a>

### `get_position_offset() → Vector2`

[graph_element.cpp, строка 114](../source/scene/a0bb35a05e003a.html#f6)

Возвращает значение свойства `position_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/graph_element.cpp](../source/scene/a0bb35a05e003a.html)
- [scene/gui/graph_element.h](../source/scene/0505deb6a2f635.html)
