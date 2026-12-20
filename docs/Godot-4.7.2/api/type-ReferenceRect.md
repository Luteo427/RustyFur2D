# ReferenceRect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ReferenceRect.xml)

Прямоугольный блок для проектирования пользовательских интерфейсов.

Прямоугольный блок, отображающий только цветную рамку вокруг себя (см. `Control.get_rect`). Его можно использовать для визуализации границ узла [Control](type-Control.md) в целях тестирования.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-fbad32badfae63"></a>

### `border_color`

Тип `Color` · Запись `set_border_color` · Чтение `get_border_color` · По умолчанию `Color(1, 0, 0, 1)`

Устанавливает цвет границы [ReferenceRect](type-ReferenceRect.md).

<a id="entry-efbae85a902588"></a>

### `border_width`

Тип `float` · Запись `set_border_width` · Чтение `get_border_width` · По умолчанию `1.0`

Устанавливает ширину границы [ReferenceRect](type-ReferenceRect.md). Граница увеличивается как внутрь, так и наружу относительно прямоугольного блока.

<a id="entry-797d092f450920"></a>

### `editor_only`

Тип `bool` · Запись `set_editor_only` · Чтение `get_editor_only` · По умолчанию `true`

Если `true`, [ReferenceRect](type-ReferenceRect.md) будет виден только в редакторе. В противном случае [ReferenceRect](type-ReferenceRect.md) будет виден в запущенном проекте.

## Дополнительные методы в дампе Windows

<a id="entry-4bf2205a788599"></a>

### `get_border_color() → Color`

[reference_rect.cpp, строка 58](../source/scene/80dd637ace9d02.html#f2)

Возвращает значение свойства `border_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c4c4832a008ad1"></a>

### `set_border_color(color: Color) → void`

[reference_rect.cpp, строка 49](../source/scene/80dd637ace9d02.html#f1)

Записывает значение свойства `border_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0819dd6fe7acd9"></a>

### `get_border_width() → float`

[reference_rect.cpp, строка 72](../source/scene/80dd637ace9d02.html#f4)

Возвращает значение свойства `border_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-caa34609cdb1c6"></a>

### `set_border_width(width: float) → void`

[reference_rect.cpp, строка 62](../source/scene/80dd637ace9d02.html#f3)

Записывает значение свойства `border_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0ade0d55bd455e"></a>

### `get_editor_only() → bool`

[reference_rect.cpp, строка 85](../source/scene/80dd637ace9d02.html#f6)

Возвращает значение свойства `editor_only`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cd91ba178edcf4"></a>

### `set_editor_only(enabled: bool) → void`

[reference_rect.cpp, строка 76](../source/scene/80dd637ace9d02.html#f5)

Записывает значение свойства `editor_only`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/gui/reference_rect.cpp](../source/scene/80dd637ace9d02.html)
