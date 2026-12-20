# StyleBox

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StyleBox.xml)

Абстрактный базовый класс для определения стилизованных рамок для элементов пользовательского интерфейса UI.

[StyleBox](type-StyleBox.md) — абстрактный базовый класс для рисования стилизованных рамок для элементов пользовательского интерфейса. Он используется для панелей, кнопок, фонов [LineEdit](type-LineEdit.md), фонов [Tree](type-Tree.md) и т. д., а также для тестирования маски прозрачности для сигналов указателя. Если тест маски не пройден на [StyleBox](type-StyleBox.md), назначенном в качестве маски для элемента управления, щелчки и сигналы движения будут проходить через него к расположенному ниже.
**Примечание:** Для узлов управления, имеющих *Свойства темы*, `фокус` [StyleBox](type-StyleBox.md) отображается поверх `нормального`, `наведенного` или `нажатого` [StyleBox](type-StyleBox.md). Это делает `фокус` [StyleBox](type-StyleBox.md) более пригодным для повторного использования в разных узлах.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-76eaa42ff30a92"></a>

### `_draw(to_canvas_item: RID, rect: Rect2) → void`

Модификаторы `virtual required const`

Даёт реализации StyleBox возможность записать команды рисования в переданный canvas item для заданного прямоугольника.

<a id="entry-722cd22a6a55ad"></a>

### `_get_draw_rect(rect: Rect2) → Rect2`

Модификаторы `virtual const`

Возвращает фактический прямоугольник рисования для запрошенного прямоугольника. Базовая реализация использует исходный прямоугольник.

<a id="entry-4803d31976ee09"></a>

### `_get_minimum_size() → Vector2`

Модификаторы `virtual const`

Виртуальный метод, реализуемый пользователем. Возвращает минимальный размер, который stylebox должен учитывать при рисовании. По умолчанию `get_minimum_size` учитывает только поля содержимого. Этот метод можно переопределить, чтобы добавить еще одно ограничение размера. Будет использоваться комбинация поведения по умолчанию и вывода этого метода для учета обоих размеров.

<a id="entry-9581e964c552c0"></a>

### `_test_mask(point: Vector2, rect: Rect2) → bool`

Модификаторы `virtual const`

Проверяет принадлежность точки маске StyleBox в данном прямоугольнике. Базовый путь при отсутствии переопределения возвращает true.

<a id="entry-1cf01f9782bc50"></a>

### `draw(canvas_item: RID, rect: Rect2) → void`

[style_box.cpp, строка 93](../source/scene/15446c90be1183.html#f7)

Модификаторы `const`

Рисует stylebox, используя элемент холста, идентифицированный заданным [RID](type-RID.md).
Значение [RID](type-RID.md) может быть либо результатом `CanvasItem.get_canvas_item`, вызванного на существующем узле, производном от [CanvasItem](type-CanvasItem.md), либо непосредственно в результате создания элемента холста в [RenderingServer](type-RenderingServer.md) с помощью `RenderingServer.canvas_item_create`.

<a id="entry-777e4d1136dbb3"></a>

### `get_content_margin(margin: int) → float`

[style_box.cpp, строка 73](../source/scene/15446c90be1183.html#f4)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает поле по умолчанию для указанного `Side`.

<a id="entry-06f9337a323cc3"></a>

### `get_current_item_drawn() → CanvasItem`

[style_box.cpp, строка 105](../source/scene/15446c90be1183.html#f9)

Модификаторы `const`

Возвращает [CanvasItem](type-CanvasItem.md), который обрабатывает свой обратный вызов `CanvasItem.NOTIFICATION_DRAW` или `CanvasItem._draw` в данный момент.

<a id="entry-0a01a7e353bf28"></a>

### `get_margin(margin: int) → float`

[style_box.cpp, строка 79](../source/scene/15446c90be1183.html#f5)

Модификаторы `const`

Аргумент `margin` · Перечисление `Side`

Возвращает смещение поля содержимого для указанного `Side`. 
Положительные значения уменьшают размер внутрь, в отличие от значений полей [Control](type-Control.md).

<a id="entry-38499d00a3ef6b"></a>

### `get_minimum_size() → Vector2`

[style_box.cpp, строка 36](../source/scene/15446c90be1183.html#f0)

Модификаторы `const`

Возвращает минимальный размер, до которого можно уменьшить этот stylebox.

<a id="entry-2372ee06af45ab"></a>

### `get_offset() → Vector2`

[style_box.cpp, строка 89](../source/scene/15446c90be1183.html#f6)

Модификаторы `const`

Возвращает «смещение» stylebox. Эта вспомогательная функция возвращает значение, эквивалентное `Vector2(style.get_margin(MARGIN_LEFT), style.get_margin(MARGIN_TOP))`.

<a id="entry-928c6d81370eaa"></a>

### `set_content_margin(margin: int, offset: float) → void`

[style_box.cpp, строка 51](../source/scene/15446c90be1183.html#f1)

Аргумент `margin` · Перечисление `Side`

Устанавливает значение по умолчанию для указанного `Side` на `offset` пикселей.

<a id="entry-7c0a14ef77ee9c"></a>

### `set_content_margin_all(offset: float) → void`

[style_box.cpp, строка 58](../source/scene/15446c90be1183.html#f2)

Устанавливает поле по умолчанию на `offset` пикселей для всех сторон.

<a id="entry-faedefea537ece"></a>

### `test_mask(point: Vector2, rect: Rect2) → bool`

[style_box.cpp, строка 109](../source/scene/15446c90be1183.html#f10)

Модификаторы `const`

Проверяем позицию в прямоугольнике и даем ответ, прошла ли она тест на маску.

## Свойства

<a id="entry-5d273bc75d60c2"></a>

### `content_margin_bottom`

Тип `float` · Запись `set_content_margin` · Чтение `get_content_margin` · По умолчанию `-1.0`

Нижнее поле для содержимого этого блока стиля. Увеличение этого значения уменьшает доступное для содержимого пространство снизу.
Если это значение отрицательное, оно игнорируется, и вместо него используется поле, специфичное для дочернего элемента. Например, для [StyleBoxFlat](type-StyleBoxFlat.md) вместо этого используется толщина границы (если таковая имеется).
Код, использующий этот блок стиля, должен решить, что это за содержимое: например, [Button](type-Button.md) учитывает это поле содержимого для текстового содержимого кнопки.
`get_margin` следует использовать для получения этого значения как потребителя вместо прямого чтения этих свойств. Это связано с тем, что он правильно учитывает отрицательные значения и резервный вариант, упомянутый выше.

<a id="entry-bd22d98afa681f"></a>

### `content_margin_left`

Тип `float` · Запись `set_content_margin` · Чтение `get_content_margin` · По умолчанию `-1.0`

Левое поле для содержимого этого блока стиля. Увеличение этого значения уменьшает пространство, доступное для содержимого слева.
Дополнительные соображения см. в `content_margin_bottom`.

<a id="entry-f21e2fb6004784"></a>

### `content_margin_right`

Тип `float` · Запись `set_content_margin` · Чтение `get_content_margin` · По умолчанию `-1.0`

Правое поле для содержимого этого блока стиля. Увеличение этого значения уменьшает пространство, доступное для содержимого справа.
Дополнительные соображения см. в `content_margin_bottom`.

<a id="entry-d2cc1b25bca19f"></a>

### `content_margin_top`

Тип `float` · Запись `set_content_margin` · Чтение `get_content_margin` · По умолчанию `-1.0`

Верхнее поле для содержимого этого блока стиля. Увеличение этого значения уменьшает пространство, доступное для содержимого сверху.
Дополнительные соображения см. в `content_margin_bottom`.

## Реализация в исходниках

- [scene/resources/style_box.cpp](../source/scene/15446c90be1183.html)
- [scene/resources/style_box.h](../source/scene/5d964a06a1c9a4.html)
