# Container

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Container.xml)

Базовый класс для всех контейнеров GUI.

Базовый класс для всех контейнеров GUI. [Контейнер] автоматически упорядочивает свои дочерние элементы управления определенным образом. Этот класс может быть унаследован для создания пользовательских типов контейнеров.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Методы

<a id="entry-b8797a3f4aae9a"></a>

### `_get_allowed_size_flags_horizontal() → PackedInt32Array`

Модификаторы `virtual const`

Реализуйте возврат списка разрешенных горизонтальных `Control.SizeFlags` для дочерних узлов. Это технически не препятствует использованию любых других флагов размера, если ваша реализация требует этого. Это только ограничивает возможности, доступные пользователю в доке Inspector.
**Примечание:** Отсутствие флагов размера равнозначно наличию `Control.SIZE_SHRINK_BEGIN`. Таким образом, это значение всегда неявно разрешено.

<a id="entry-ccf93a4842a7c6"></a>

### `_get_allowed_size_flags_vertical() → PackedInt32Array`

Модификаторы `virtual const`

Реализуйте возврат списка разрешенных вертикальных `Control.SizeFlags` для дочерних узлов. Это технически не препятствует использованию любых других флагов размера, если ваша реализация требует этого. Это только ограничивает возможности, доступные пользователю в доке Inspector.
**Примечание:** Отсутствие флагов размера равнозначно наличию `Control.SIZE_SHRINK_BEGIN`. Таким образом, это значение всегда неявно разрешено.

<a id="entry-12b59d3b902504"></a>

### `fit_child_in_rect(child: Control, rect: Rect2) → void`

[container.cpp, строка 109](../source/scene/2dd459db50002d.html#f6)

Вписать дочерний элемент управления в заданный прямоугольник. Это в основном помощник для создания пользовательских классов контейнеров.

<a id="entry-f4d76b23ce268b"></a>

### `queue_sort() → void`

[container.cpp, строка 156](../source/scene/2dd459db50002d.html#f7)

Очередь курорта содержащихся потомков. Это вызывается автоматически в любом случае, но может быть вызвано по запросу.

## Свойства

<a id="entry-88c776102279d9"></a>

### `accessibility_region`

Тип `bool` · Запись `set_accessibility_region` · Чтение `is_accessibility_region` · По умолчанию `false`

Если `true`, этот контейнер помечается как область для обеспечения доступности. Используйте `Control.accessibility_name`, чтобы присвоить области описательное имя. Программы чтения с экрана могут перемещаться между областями с помощью навигации по ориентирам.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Container.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-56038049ac7c13"></a>

### `propagate_maximum_size`

Тип `bool` · Запись `set_propagate_maximum_size` · Чтение `is_propagating_maximum_size` · Переопределяет `Control` · По умолчанию `true`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Container.

Если `true`, дочерние элементы этого элемента управления будут использовать значение, возвращаемое `get_combined_maximum_size`, в своих собственных расчетах размера.

## Сигналы

<a id="entry-c1e1a67e79968f"></a>

### `pre_sort_children()`

Выдается, когда дочерние собираются сортироваться.

<a id="entry-7d9de6e3c462e7"></a>

### `sort_children()`

Выдается, когда требуется сортировка дочерних элементов.

## Константы и перечисления

<a id="entry-4a0afd47db5d0b"></a>

### `NOTIFICATION_PRE_SORT_CHILDREN`

Значение `50`

Уведомление непосредственно перед сортировкой детей на случай, если что-то нужно обработать заранее.

<a id="entry-2a22a3b3aa314d"></a>

### `NOTIFICATION_SORT_CHILDREN`

Значение `51`

Уведомление о необходимости немедленного выполнения при сортировке детей.

## Дополнительные методы в дампе Windows

<a id="entry-95d84c154d41ff"></a>

### `set_accessibility_region(region: bool) → void`

[container.cpp, строка 238](../source/scene/2dd459db50002d.html#f12)

Записывает значение свойства `accessibility_region`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d4f8e0c79eec00"></a>

### `is_accessibility_region() → bool`

[container.cpp, строка 246](../source/scene/2dd459db50002d.html#f13)

Возвращает значение свойства `accessibility_region`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/container.cpp](../source/scene/2dd459db50002d.html)
