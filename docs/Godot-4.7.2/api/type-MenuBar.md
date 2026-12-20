# MenuBar

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MenuBar.xml)

Горизонтальная строка меню, создающая меню для каждого дочернего элемента [PopupMenu](type-PopupMenu.md).

Горизонтальная строка меню, которая создает меню для каждого дочернего элемента [PopupMenu](type-PopupMenu.md). Новые элементы создаются путем добавления [PopupMenu](type-PopupMenu.md) к этому узлу. Заголовок элемента определяется `Window.title` или именем узла, если `Window.title` пуст. Заголовок элемента можно переопределить с помощью `set_menu_title`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-2907b8e093b299"></a>

### `get_menu_count() → int`

[menu_bar.cpp, строка 891](../source/scene/20717502846b28.html#f34)

Модификаторы `const`

Возвращает количество пунктов меню.

<a id="entry-7cc6aeb318275a"></a>

### `get_menu_popup(menu: int) → PopupMenu`

[menu_bar.cpp, строка 980](../source/scene/20717502846b28.html#f43)

Модификаторы `const`

Возвращает [PopupMenu](type-PopupMenu.md), связанный с пунктом меню.

<a id="entry-b3592c5da7af26"></a>

### `get_menu_title(menu: int) → String`

[menu_bar.cpp, строка 918](../source/scene/20717502846b28.html#f36)

Модификаторы `const`

Возвращает заголовок пункта меню.

<a id="entry-24e76d35082be0"></a>

### `get_menu_tooltip(menu: int) → String`

[menu_bar.cpp, строка 938](../source/scene/20717502846b28.html#f38)

Модификаторы `const`

Возвращает подсказку пункта меню.

<a id="entry-887a9d4a97a4e1"></a>

### `is_menu_disabled(menu: int) → bool`

[menu_bar.cpp, строка 956](../source/scene/20717502846b28.html#f40)

Модификаторы `const`

Возвращает `true`, если пункт меню отключен.

<a id="entry-182edaec94d68b"></a>

### `is_menu_hidden(menu: int) → bool`

[menu_bar.cpp, строка 975](../source/scene/20717502846b28.html#f42)

Модификаторы `const`

Возвращает `true`, если пункт меню скрыт.

<a id="entry-8148ebeabce9fd"></a>

### `is_native_menu() → bool`

[menu_bar.cpp, строка 200](../source/scene/20717502846b28.html#f4)

Модификаторы `const`

Возвращает `true`, если текущее глобальное меню системы поддерживается и используется этим [MenuBar](type-MenuBar.md).

<a id="entry-02913e8c4e19f0"></a>

### `set_disable_shortcuts(disabled: bool) → void`

[menu_bar.cpp, строка 800](../source/scene/20717502846b28.html#f22)

Если `true`, сочетания клавиш отключены и не могут использоваться для активации кнопки.

<a id="entry-cc322360a1da5e"></a>

### `set_menu_disabled(menu: int, disabled: bool) → void`

[menu_bar.cpp, строка 943](../source/scene/20717502846b28.html#f39)

Если `true`, пункт меню отключен.

<a id="entry-285bfecb7079d0"></a>

### `set_menu_hidden(menu: int, hidden: bool) → void`

[menu_bar.cpp, строка 961](../source/scene/20717502846b28.html#f41)

Если `true`, пункт меню скрыт.

<a id="entry-976079ad1f10bd"></a>

### `set_menu_title(menu: int, title: String) → void`

[menu_bar.cpp, строка 895](../source/scene/20717502846b28.html#f35)

Устанавливает заголовок пункта меню.

<a id="entry-0198a16042c6c6"></a>

### `set_menu_tooltip(menu: int, tooltip: String) → void`

[menu_bar.cpp, строка 923](../source/scene/20717502846b28.html#f37)

Устанавливает подсказку для пункта меню.

## Свойства

<a id="entry-e3cf2743fa2bc3"></a>

### `flat`

Тип `bool` · Запись `set_flat` · Чтение `is_flat` · По умолчанию `false`

Плоский [MenuBar](type-MenuBar.md) не отображает оформление элементов.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `3`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для MenuBar.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

<a id="entry-be7f878fd6e622"></a>

### `prefer_global_menu`

Тип `bool` · Запись `set_prefer_global_menu` · Чтение `is_prefer_global_menu` · По умолчанию `true`

Если `true`, [MenuBar](type-MenuBar.md) будет использовать системное глобальное меню, если поддерживается.
**Примечание:** Если `true` и глобальное меню поддерживается, этот узел не отображается, имеет нулевой размер, а все его дочерние узлы, за исключением [PopupMenu](type-PopupMenu.md), недоступны.
**Примечание:** Это свойство переопределяет значение свойства `PopupMenu.prefer_native_menu` дочерних узлов.

<a id="entry-6ddc9c40ad3b2b"></a>

### `start_index`

Тип `int` · Запись `set_start_index` · Чтение `get_start_index` · По умолчанию `-1`

Порядок расположения в глобальном меню для вставки элементов [MenuBar](type-MenuBar.md). Все элементы меню в [MenuBar](type-MenuBar.md) всегда вставляются как непрерывный диапазон. Меню с меньшим `start_index` вставляются первыми. Меню с `start_index`, равным `-1`, вставляются последними.

<a id="entry-3c11a6035144c0"></a>

### `switch_on_hover`

Тип `bool` · Запись `set_switch_on_hover` · Чтение `is_switch_on_hover` · По умолчанию `true`

Если `true`, то при наведении курсора на пункт меню текущее [PopupMenu](type-PopupMenu.md) закроется и откроется другое.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `Control.TextDirection` · По умолчанию `0`

Направление написания базового текста.

## Элементы темы

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

[Color](type-Color.md) текста по умолчанию для пункта меню.

<a id="entry-376ca23ecf43dc"></a>

### `font_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

[Color](type-Color.md) текста используется, когда пункт меню отключен.

<a id="entry-14d0198a2a2b73"></a>

### `font_focus_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

[Color](type-Color.md) текста, используемый, когда элемент меню находится в фокусе. Заменяет только обычный цвет текста элемента меню. Отключенные, наведенные и нажатые состояния имеют приоритет над этим цветом.

<a id="entry-a59f2d3a0f8fa1"></a>

### `font_hover_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

[Color](type-Color.md) текста, используемый при наведении курсора на пункт меню.

<a id="entry-fb349ae6a9c799"></a>

### `font_hover_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при наведении курсора на пункт меню и нажатии на него.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста пункта меню.

<a id="entry-feb8954be3ab94"></a>

### `font_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при нажатии на пункт меню.

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное пространство между пунктами меню.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md) текста пункта меню.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста пункта меню.

<a id="entry-ad59620ce94dc1"></a>

### `disabled`

Категория темы `style` · Тип `StyleBox` · keywords `enabled`

[StyleBox](type-StyleBox.md) используется, когда элемент меню отключен.

<a id="entry-1729ec0340db69"></a>

### `disabled_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда элемент меню отключен (для макетов с направлением справа налево).

<a id="entry-dc943f7427520e"></a>

### `hover`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при наведении курсора на пункт меню.

<a id="entry-225579ae5b3cfb"></a>

### `hover_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при наведении курсора на элемент меню (для макетов с направлением справа налево).

<a id="entry-340170e714e026"></a>

### `hover_pressed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при одновременном нажатии на элемент меню и наведении на него курсора.

<a id="entry-d587a6c0d9cfeb"></a>

### `hover_pressed_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при одновременном нажатии на элемент меню и наведении на него курсора (для макетов с направлением справа налево).

<a id="entry-d8f4515963973b"></a>

### `normal`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) по умолчанию для пункта меню.

<a id="entry-1db19a94b75bb1"></a>

### `normal_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) по умолчанию для пункта меню (для макетов справа налево).

<a id="entry-a1c1483feea6c7"></a>

### `pressed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при нажатии на пункт меню.

<a id="entry-eb0a9c6ad218f0"></a>

### `pressed_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при нажатии на элемент меню (для макетов с направлением справа налево).

## Дополнительные методы в дампе Windows

<a id="entry-07a42519b0240c"></a>

### `set_switch_on_hover(enable: bool) → void`

[menu_bar.cpp, строка 792](../source/scene/20717502846b28.html#f20)

Записывает значение свойства `switch_on_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9e9bb006638b8"></a>

### `is_switch_on_hover() → bool`

[menu_bar.cpp, строка 796](../source/scene/20717502846b28.html#f21)

Возвращает значение свойства `switch_on_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb92c14e5c3361"></a>

### `set_prefer_global_menu(enabled: bool) → void`

[menu_bar.cpp, строка 854](../source/scene/20717502846b28.html#f31)

Записывает значение свойства `prefer_global_menu`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5990adb82077ec"></a>

### `is_prefer_global_menu() → bool`

[menu_bar.cpp, строка 865](../source/scene/20717502846b28.html#f32)

Возвращает значение свойства `prefer_global_menu`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4055960d08f162"></a>

### `set_text_direction(direction: enum::Control.TextDirection) → void`

[menu_bar.cpp, строка 804](../source/scene/20717502846b28.html#f23)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1916ae04c67d1e"></a>

### `get_text_direction() → enum::Control.TextDirection`

[menu_bar.cpp, строка 813](../source/scene/20717502846b28.html#f24)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[menu_bar.cpp, строка 817](../source/scene/20717502846b28.html#f25)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[menu_bar.cpp, строка 825](../source/scene/20717502846b28.html#f26)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e43501b2db0e13"></a>

### `set_flat(enabled: bool) → void`

[menu_bar.cpp, строка 829](../source/scene/20717502846b28.html#f27)

Записывает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b85ad620d2f049"></a>

### `is_flat() → bool`

[menu_bar.cpp, строка 836](../source/scene/20717502846b28.html#f28)

Возвращает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12bea74aab9d7f"></a>

### `set_start_index(enabled: int) → void`

[menu_bar.cpp, строка 840](../source/scene/20717502846b28.html#f29)

Записывает значение свойства `start_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0089e37a7abce9"></a>

### `get_start_index() → int`

[menu_bar.cpp, строка 850](../source/scene/20717502846b28.html#f30)

Возвращает значение свойства `start_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/menu_bar.cpp](../source/scene/20717502846b28.html)
- [scene/gui/menu_bar.h](../source/scene/6ac3346fda8772.html)
