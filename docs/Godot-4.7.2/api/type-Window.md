# Window

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Window.xml)

Базовый класс для всех окон, диалоговых окон и всплывающих окон.

Узел, создающий окно. Окно может быть как собственным системным окном, так и встроенным в другое [Window](type-Window.md) (см. `Viewport.gui_embed_subwindows`).
Во время выполнения [Window](type-Window.md) не будут автоматически закрываться при запросе. Вам нужно обработать это вручную с помощью сигнала `close_requested` (это применимо как к нажатию кнопки закрытия, так и к щелчку за пределами всплывающего окна).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [HDR output](../manual/tutorials/rendering/hdr_output.html)
- [Multiple Windows demo](https://github.com/godotengine/godot-demo-projects/tree/master/misc/multiple_windows)

## Методы

<a id="entry-bfe1568d990535"></a>

### `_get_contents_minimum_size() → Vector2`

[window.cpp, строка 1954](../source/scene/98ae49b43f623c.html#f102)

Модификаторы `virtual const`

Виртуальный метод, реализуемый пользователем. Переопределяет значение, возвращаемое `get_contents_minimum_size`.

<a id="entry-4b9eef1291a107"></a>

### `add_theme_color_override(name: StringName, color: Color) → void`

[window.cpp, строка 2950](../source/scene/98ae49b43f623c.html#f172)

Создает локальное переопределение для темы [Color](type-Color.md) с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_color_override`.
См. также `get_theme_color` и `Control.add_theme_color_override` для получения дополнительных сведений.

<a id="entry-523fdab8aa6801"></a>

### `add_theme_constant_override(name: StringName, constant: int) → void`

[window.cpp, строка 2956](../source/scene/98ae49b43f623c.html#f173)

Создает локальное переопределение для константы темы с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_constant_override`.
См. также `get_theme_constant`.

<a id="entry-8499ed428364b3"></a>

### `add_theme_font_override(name: StringName, font: Font) → void`

[window.cpp, строка 2931](../source/scene/98ae49b43f623c.html#f170)

Создает локальное переопределение для темы [Font](type-Font.md) с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_font_override`.
См. также `get_theme_font`.

<a id="entry-ae37cdab1749a0"></a>

### `add_theme_font_size_override(name: StringName, font_size: int) → void`

[window.cpp, строка 2944](../source/scene/98ae49b43f623c.html#f171)

Создает локальное переопределение для размера шрифта темы с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_font_size_override`.
См. также `get_theme_font_size`.

<a id="entry-6b83e338947a91"></a>

### `add_theme_icon_override(name: StringName, texture: Texture2D) → void`

[window.cpp, строка 2905](../source/scene/98ae49b43f623c.html#f168)

Создает локальное переопределение для значка темы с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_icon_override`.
См. также `get_theme_icon`.

<a id="entry-762752cfe49f48"></a>

### `add_theme_stylebox_override(name: StringName, stylebox: StyleBox) → void`

Создает локальное переопределение для темы [StyleBox](type-StyleBox.md) с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_stylebox_override`.
См. также `get_theme_stylebox` и `Control.add_theme_stylebox_override` для получения дополнительных сведений.

<a id="entry-ab2d1bdb9ecef6"></a>

### `begin_bulk_theme_override() → void`

[window.cpp, строка 3065](../source/scene/98ae49b43f623c.html#f189)

Запрещает методам `*_theme_*_override` выдавать `NOTIFICATION_THEME_CHANGED` до тех пор, пока не будет вызван `end_bulk_theme_override`.

<a id="entry-56e10773ee2c07"></a>

### `can_draw() → bool`

[window.cpp, строка 656](../source/scene/98ae49b43f623c.html#f41)

Модификаторы `const`

Возвращает, отображается ли окно на экране.

<a id="entry-d0a83c1a8a3f5f"></a>

### `child_controls_changed() → void`

[window.cpp, строка 1970](../source/scene/98ae49b43f623c.html#f103)

Запрашивает обновление размера [Window](type-Window.md) для соответствия базовым узлам [Control](type-Control.md).

<a id="entry-51415b15f316ab"></a>

### `end_bulk_theme_override() → void`

[window.cpp, строка 3070](../source/scene/98ae49b43f623c.html#f190)

Завершает массовое обновление переопределения темы. См. `begin_bulk_theme_override`.

<a id="entry-87f7815088a955"></a>

### `get_contents_minimum_size() → Vector2`

[window.cpp, строка 2360](../source/scene/98ae49b43f623c.html#f126)

Модификаторы `const`

Возвращает объединенный минимальный размер из дочерних узлов [Control](type-Control.md) окна. Используйте `child_controls_changed`, чтобы обновить его при изменении дочерних узлов.
Значение, возвращаемое этим методом, можно переопределить с помощью `_get_contents_minimum_size`.

<a id="entry-e31d9f239a76c9"></a>

### `get_flag(flag: int) → bool`

[window.cpp, строка 573](../source/scene/98ae49b43f623c.html#f31)

Модификаторы `const`

Аргумент `flag` · Перечисление `Window.Flags`

Возвращает `true`, если установлен `flag`.

<a id="entry-d5535e5c680406"></a>

### `get_focused_window() → Window`

[window.h, строка 545](../source/scene/1205bb29396700.html#f7)

Модификаторы `static`

Возвращает фокусированное окно.

<a id="entry-b1e2ffbcba4892"></a>

### `get_layout_direction() → int`

[window.cpp, строка 3139](../source/scene/98ae49b43f623c.html#f196)

Модификаторы `const`

Перечисление результата `Window.LayoutDirection`

Возвращает направление макета и направление написания текста.

<a id="entry-b3aa3b7e05694c"></a>

### `get_output_max_linear_value() → float`

[window.cpp, строка 610](../source/scene/98ae49b43f623c.html#f35)

Модификаторы `const`

Возвращает максимальное значение для линейных компонентов цвета, которое может быть отображено в этом окне, независимо от вывода SDR или HDR. Возвращает `1.0`, если HDR не включен или не поддерживается. Сигнал `output_max_linear_value_changed` испускается при каждом изменении этого значения.
Это значение используется тональной компрессией и другими эффектами [Environment](type-Environment.md) для обеспечения того, чтобы яркие цвета отображались в диапазоне, доступном для этого окна. При использовании этого максимального линейного значения в вашем проекте оно должно использоваться только для вывода цветов непосредственно на экран без тональной компрессии и без влияния на освещение, эффекты постобработки или окружающие цвета. Ниже приведён пример, который создаёт самый яркий фиолетовый цвет, который может отобразить экран:



```gdscript
func _process(_delta):
	# output_max_linear_value может часто меняться, поэтому делайте это в каждом кадре.
	var max_linear_value = get_window().get_output_max_linear_value()
	# Замените это на ваш цвет:
	var original_color = Color.PURPLE
	# Нормализуйте до max_linear_value, чтобы получить максимально яркий цвет,
	# независимо от вывода SDR или HDR:
	var bright_color = normalize_color(original_color, max_linear_value)


func normalize_color(srgb_color, max_linear_value = 1.0):
	# Цвет должен быть линейно закодирован для использования математических операций.
	var linear_color = srgb_color.srgb_to_linear()
	var max_rgb_value = maxf(linear_color.r, maxf(linear_color.g, linear_color.b))
	var brightness_scale = max_linear_value / max_rgb_value
	linear_color *= brightness_scale
	# Отмена изменений альфа-канала, который не должен изменяться.
	linear_color.a = srgb_color.a
	# Преобразование обратно в нелинейную кодировку sRGB, которая требуется для Color
	# в Godot, если не указано иное.
	return linear_color.linear_to_srgb()
```



**Примечание:** Вам необходимо преобразовать sRGB-цвета в линейные перед умножением на это значение для получения корректных результатов.

<a id="entry-8fe28541cb071b"></a>

### `get_position_with_decorations() → Vector2i`

[window.cpp, строка 437](../source/scene/98ae49b43f623c.html#f20)

Модификаторы `const`

Возвращает позицию окна, включая его границу.
**Примечание:** Если `visible` равно `false`, этот метод возвращает то же значение, что и `position`.

<a id="entry-6d8750048098ed"></a>

### `get_size_with_decorations() → Vector2i`

[window.cpp, строка 455](../source/scene/98ae49b43f623c.html#f21)

Модификаторы `const`

Возвращает размер окна, включая его границу.
**Примечание:** Если `visible` равно `false`, этот метод возвращает то же значение, что и `size`.

<a id="entry-f4914b4bbd8555"></a>

### `get_theme_color(name: StringName, theme_type: StringName = &"") → Color`

[window.cpp, строка 2726](../source/scene/98ae49b43f623c.html#f158)

Модификаторы `const`

Возвращает [Color](type-Color.md) из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет элемент цвета с указанными `name` и `theme_type`.
Подробнее см. `Control.get_theme_color`.

<a id="entry-699b4f54d8944d"></a>

### `get_theme_constant(name: StringName, theme_type: StringName = &"") → int`

[window.cpp, строка 2750](../source/scene/98ae49b43f623c.html#f159)

Модификаторы `const`

Возвращает константу из первой совпадающей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет константный элемент с указанными `name` и `theme_type`.
Подробнее см. `Control.get_theme_color`.

<a id="entry-c89fdeee98fa44"></a>

### `get_theme_default_base_scale() → float`

[window.cpp, строка 3048](../source/scene/98ae49b43f623c.html#f186)

Модификаторы `const`

Возвращает базовое значение масштаба по умолчанию из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет допустимое значение `Theme.default_base_scale`.
Подробнее см. в `Control.get_theme_color`.

<a id="entry-e9475efab1061a"></a>

### `get_theme_default_font() → Font`

[window.cpp, строка 3053](../source/scene/98ae49b43f623c.html#f187)

Модификаторы `const`

Возвращает значение по умолчанию для font из первого подходящего [Theme](type-Theme.md) в дереве, если [Theme](type-Theme.md) имеет допустимое значение `Theme.default_font`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-09bc48f0de0929"></a>

### `get_theme_default_font_size() → int`

[window.cpp, строка 3058](../source/scene/98ae49b43f623c.html#f188)

Модификаторы `const`

Возвращает значение по умолчанию для font size из первого подходящего [Theme](type-Theme.md) в дереве, если [Theme](type-Theme.md) имеет допустимое значение `Theme.default_font_size`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-761745813c289c"></a>

### `get_theme_font(name: StringName, theme_type: StringName = &"") → Font`

[window.cpp, строка 2678](../source/scene/98ae49b43f623c.html#f156)

Модификаторы `const`

Возвращает [Font](type-Font.md) из первого подходящего [Theme](type-Theme.md) в дереве, если в [Theme](type-Theme.md) есть элемент font с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-fdd203c4fe9639"></a>

### `get_theme_font_size(name: StringName, theme_type: StringName = &"") → int`

[window.cpp, строка 2702](../source/scene/98ae49b43f623c.html#f157)

Модификаторы `const`

Возвращает font size из первого подходящего [Theme](type-Theme.md) в дереве, если в [Theme](type-Theme.md) есть элемент font size с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-d7cefa90c473f9"></a>

### `get_theme_icon(name: StringName, theme_type: StringName = &"") → Texture2D`

[window.cpp, строка 2630](../source/scene/98ae49b43f623c.html#f154)

Модификаторы `const`

Возвращает icon из первого подходящего [Theme](type-Theme.md) в дереве, если в [Theme](type-Theme.md) есть элемент icon с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-d73a5656c345d6"></a>

### `get_theme_stylebox(name: StringName, theme_type: StringName = &"") → StyleBox`

[window.cpp, строка 2654](../source/scene/98ae49b43f623c.html#f155)

Модификаторы `const`

Возвращает [StyleBox](type-StyleBox.md) из первого подходящего [Theme](type-Theme.md) в дереве, если в [Theme](type-Theme.md) есть элемент stylebox с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-0e7a6aef9736da"></a>

### `get_window_id() → int`

[window.cpp, строка 1908](../source/scene/98ae49b43f623c.html#f97)

Модификаторы `const`

Возвращает ID окна.

<a id="entry-c019935d92c958"></a>

### `grab_focus() → void`

[window.cpp, строка 2378](../source/scene/98ae49b43f623c.html#f128)

Заставляет окно захватывать фокус, позволяя ему получать пользовательский ввод.

<a id="entry-1799147b195bf6"></a>

### `has_focus() → bool`

[window.cpp, строка 2387](../source/scene/98ae49b43f623c.html#f129)

Модификаторы `const`

Возвращает `true`, если окно находится в фокусе.

<a id="entry-d8cd017f3a2ef5"></a>

### `has_theme_color(name: StringName, theme_type: StringName = &"") → bool`

[window.cpp, строка 2869](../source/scene/98ae49b43f623c.html#f166)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующий [Theme](type-Theme.md), в котором есть элемент color с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-f8ec9ea5a1d123"></a>

### `has_theme_color_override(name: StringName) → bool`

[window.cpp, строка 3034](../source/scene/98ae49b43f623c.html#f184)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для темы [Color](type-Color.md) с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_color_override`.

<a id="entry-ee4535d2d5dd66"></a>

### `has_theme_constant(name: StringName, theme_type: StringName = &"") → bool`

[window.cpp, строка 2886](../source/scene/98ae49b43f623c.html#f167)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующий [Theme](type-Theme.md), в котором есть элемент constant с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-21ea8c24e0ea9e"></a>

### `has_theme_constant_override(name: StringName) → bool`

[window.cpp, строка 3040](../source/scene/98ae49b43f623c.html#f185)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для константы темы с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_constant_override`.

<a id="entry-e2ee9778d0d045"></a>

### `has_theme_font(name: StringName, theme_type: StringName = &"") → bool`

[window.cpp, строка 2835](../source/scene/98ae49b43f623c.html#f164)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующий [Theme](type-Theme.md), в котором есть элемент font с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-a090104a7e2d2c"></a>

### `has_theme_font_override(name: StringName) → bool`

[window.cpp, строка 3022](../source/scene/98ae49b43f623c.html#f182)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для темы [Font](type-Font.md) с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_font_override`.

<a id="entry-2e36e15d0979cc"></a>

### `has_theme_font_size(name: StringName, theme_type: StringName = &"") → bool`

[window.cpp, строка 2852](../source/scene/98ae49b43f623c.html#f165)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующий [Theme](type-Theme.md), в котором есть элемент font size с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-94a048aae8fb39"></a>

### `has_theme_font_size_override(name: StringName) → bool`

[window.cpp, строка 3028](../source/scene/98ae49b43f623c.html#f183)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для размера шрифта темы с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_font_size_override`.

<a id="entry-f7975bd9693ca0"></a>

### `has_theme_icon(name: StringName, theme_type: StringName = &"") → bool`

[window.cpp, строка 2801](../source/scene/98ae49b43f623c.html#f162)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующий [Theme](type-Theme.md), в котором есть элемент icon с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-a5db2a01415f37"></a>

### `has_theme_icon_override(name: StringName) → bool`

[window.cpp, строка 3010](../source/scene/98ae49b43f623c.html#f180)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для значка темы с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_icon_override`.

<a id="entry-df8d34f101269f"></a>

### `has_theme_stylebox(name: StringName, theme_type: StringName = &"") → bool`

[window.cpp, строка 2818](../source/scene/98ae49b43f623c.html#f163)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующий [Theme](type-Theme.md), в котором есть элемент stylebox с указанными `name` и `theme_type`.
Подробности смотрите в `Control.get_theme_color`.

<a id="entry-638627532f7abe"></a>

### `has_theme_stylebox_override(name: StringName) → bool`

[window.cpp, строка 3016](../source/scene/98ae49b43f623c.html#f181)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для темы [StyleBox](type-StyleBox.md) с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_stylebox_override`.

<a id="entry-89f45edb10a555"></a>

### `hide() → void`

[window.cpp, строка 957](../source/scene/98ae49b43f623c.html#f54)

Скрывает окно. Это не то же самое, что свернутое состояние. Со скрытым окном нельзя взаимодействовать, и его нужно сделать видимым с помощью `show`.

<a id="entry-72c68f2b7a23fc"></a>

### `is_embedded() → bool`

[window.cpp, строка 682](../source/scene/98ae49b43f623c.html#f44)

Модификаторы `const`

Возвращает `true`, если окно в данный момент встроено в другое окно.

<a id="entry-1f99865bca8012"></a>

### `is_layout_rtl() → bool`

[window.cpp, строка 3144](../source/scene/98ae49b43f623c.html#f197)

Модификаторы `const`

Возвращает `true`, если макет расположения справа налево.

<a id="entry-06776af738ff27"></a>

### `is_maximize_allowed() → bool`

[window.cpp, строка 620](../source/scene/98ae49b43f623c.html#f36)

Модификаторы `const`

Возвращает `true`, если окно можно развернуть (кнопка развернуть включена).

<a id="entry-9e74e87c21df47"></a>

### `is_using_font_oversampling() → bool`

[window.cpp, строка 3218](../source/scene/98ae49b43f623c.html#f199)

Модификаторы `const`

Возвращает `true`, если включена передискретизация шрифта. См. `set_use_font_oversampling`.

<a id="entry-418c8ae84aadd6"></a>

### `move_to_center() → void`

[window.cpp, строка 394](../source/scene/98ae49b43f623c.html#f16)

Центрирует окно на текущем экране. Если окно встроено, оно центрируется в области просмотра [Viewport](type-Viewport.md).

<a id="entry-380acd6dc41c88"></a>

### `move_to_foreground() → void`

[window.cpp, строка 650](../source/scene/98ae49b43f623c.html#f40)

Заставляет окно захватывать фокус, позволяя ему получать пользовательский ввод.

**deprecated** Вместо этого используйте `Window.grab_focus`.

<a id="entry-08bdbb7e334e5e"></a>

### `popup(rect: Rect2i = Rect2i(0, 0, 0, 0)) → void`

[window.cpp, строка 2212](../source/scene/98ae49b43f623c.html#f117)

Показывает [Window](type-Window.md) и делает его переходным (см. `transient`). Если указан `rect`, он будет установлен как размер [Window](type-Window.md). Не удается, если вызывается в главном окне.
Если `ProjectSettings.display/window/subwindows/embed_subwindows` равен `true` (режим одного окна), координаты `rect` являются глобальными и относятся к верхнему левому углу главного окна (исключая оформление окна). Если координаты позиции `rect` отрицательные, окно будет расположено за пределами главного окна и в результате может быть невидимым.
Если `ProjectSettings.display/window/subwindows/embed_subwindows` равен `false` (режим нескольких окон), координаты `rect` являются глобальными и относятся к верхнему левому углу самого левого экрана. Если координаты позиции `rect` отрицательные, окно будет размещено в верхнем левом углу экрана.
**Примечание:** `rect` должен быть в глобальных координатах, если указан.

<a id="entry-c3695d7f18f9b6"></a>

### `popup_centered(minsize: Vector2i = Vector2i(0, 0)) → void`

[window.cpp, строка 2136](../source/scene/98ae49b43f623c.html#f115)

Всплывает [Window](type-Window.md) в центре текущего экрана с опционально заданным минимальным размером. Если [Window](type-Window.md) встроено, оно будет центрировано в родительском [Viewport](type-Viewport.md).
**Примечание:** Вызов его со значением по умолчанию `minsize` эквивалентен вызову его с `size`.

<a id="entry-ce3ebc8c56a26d"></a>

### `popup_centered_clamped(minsize: Vector2i = Vector2i(0, 0), fallback_ratio: float = 0.75) → void`

[window.cpp, строка 2094](../source/scene/98ae49b43f623c.html#f114)

keywords `minsize`

Всплывает [Window](type-Window.md), центрированное внутри его родительского [Window](type-Window.md). `fallback_ratio` определяет максимальный размер [Window](type-Window.md) по отношению к его родительскому элементу.
**Примечание:** Вызов его со значением по умолчанию `minsize` эквивалентен вызову его с `size`.

<a id="entry-c092a229997feb"></a>

### `popup_centered_ratio(ratio: float = 0.8) → void`

[window.cpp, строка 2175](../source/scene/98ae49b43f623c.html#f116)

Если [Window](type-Window.md) встроено, всплывает [Window](type-Window.md) по центру внутри своего встраиваемого устройства и устанавливает его размер как `ratio` размера встраиваемого устройства.
Если [Window](type-Window.md) является собственным окном, всплывает [Window](type-Window.md) по центру внутри экрана его родительского [Window](type-Window.md) и устанавливает его размер как `ratio` размера экрана.

<a id="entry-5bb73597c2bf6b"></a>

### `popup_exclusive(from_node: Node, rect: Rect2i = Rect2i(0, 0, 0, 0)) → void`

[window.cpp, строка 2307](../source/scene/98ae49b43f623c.html#f120)

Пытается сделать этот диалог родительским для последнего эксклюзивного окна относительно `from_node`, а затем вызывает `Window.popup` для него. Диалог не должен иметь текущего родителя, в противном случае метод не выполняется.
См. также `set_unparent_when_invisible` и `Node.get_last_exclusive_window`.

<a id="entry-74c613261dbd66"></a>

### `popup_exclusive_centered(from_node: Node, minsize: Vector2i = Vector2i(0, 0)) → void`

[window.cpp, строка 2319](../source/scene/98ae49b43f623c.html#f122)

Пытается сделать этот диалог родительским для последнего эксклюзивного окна относительно `from_node`, а затем вызывает `Window.popup_centered` для него. Диалог не должен иметь текущего родителя, в противном случае метод не выполняется.
См. также `set_unparent_when_invisible` и `Node.get_last_exclusive_window`.

<a id="entry-36cf4125db12fd"></a>

### `popup_exclusive_centered_clamped(from_node: Node, minsize: Vector2i = Vector2i(0, 0), fallback_ratio: float = 0.75) → void`

[window.cpp, строка 2331](../source/scene/98ae49b43f623c.html#f124)

keywords `minsize`

Пытается сделать этот диалог родительским для последнего эксклюзивного окна относительно `from_node`, а затем вызывает `Window.popup_centered_clamped` для него. Диалог не должен иметь текущего родителя, в противном случае метод не выполняется.
См. также `set_unparent_when_invisible` и `Node.get_last_exclusive_window`.

<a id="entry-9eb5a248f395e2"></a>

### `popup_exclusive_centered_ratio(from_node: Node, ratio: float = 0.8) → void`

[window.cpp, строка 2325](../source/scene/98ae49b43f623c.html#f123)

Пытается сделать этот диалог родительским для последнего эксклюзивного окна относительно `from_node`, а затем вызывает `Window.popup_centered_ratio` для него. Диалог не должен иметь текущего родителя, в противном случае метод не выполняется.
См. также `set_unparent_when_invisible` и `Node.get_last_exclusive_window`.

<a id="entry-37450bc9ac2aa0"></a>

### `popup_exclusive_on_parent(from_node: Node, parent_rect: Rect2i) → void`

[window.cpp, строка 2313](../source/scene/98ae49b43f623c.html#f121)

Пытается сделать этот диалог родительским для последнего эксклюзивного окна относительно `from_node`, а затем вызывает `Window.popup_on_parent` для него. Диалог не должен иметь текущего родителя, в противном случае метод не выполняется.
См. также `set_unparent_when_invisible` и `Node.get_last_exclusive_window`.

<a id="entry-617a858e378819"></a>

### `popup_on_parent(parent_rect: Rect2i) → void`

[window.cpp, строка 2076](../source/scene/98ae49b43f623c.html#f113)

Всплывает [Window](type-Window.md) с позицией, смещенной на позицию родительского [Window](type-Window.md). Если [Window](type-Window.md) встроено, имеет тот же эффект, что и `popup`.

<a id="entry-d340ddcba93716"></a>

### `remove_theme_color_override(name: StringName) → void`

[window.cpp, строка 2998](../source/scene/98ae49b43f623c.html#f178)

Удаляет локальное переопределение для темы [Color](type-Color.md) с указанным `name`, ранее добавленное с помощью `add_theme_color_override` или через панель инспектора.

<a id="entry-6050612bb8ba22"></a>

### `remove_theme_constant_override(name: StringName) → void`

[window.cpp, строка 3004](../source/scene/98ae49b43f623c.html#f179)

Удаляет локальное переопределение для константы темы с указанным `name`, ранее добавленное `add_theme_constant_override` или через панель инспектора.

<a id="entry-9919d5de8502c1"></a>

### `remove_theme_font_override(name: StringName) → void`

[window.cpp, строка 2982](../source/scene/98ae49b43f623c.html#f176)

Удаляет локальное переопределение для темы [Font](type-Font.md) с указанным `name`, ранее добавленное `add_theme_font_override` или через панель инспектора.

<a id="entry-f28bb6d6ec37da"></a>

### `remove_theme_font_size_override(name: StringName) → void`

[window.cpp, строка 2992](../source/scene/98ae49b43f623c.html#f177)

Удаляет локальное переопределение размера шрифта темы с указанным `name`, ранее добавленное `add_theme_font_size_override` или через панель инспектора.

<a id="entry-dce4e0a4e962b5"></a>

### `remove_theme_icon_override(name: StringName) → void`

[window.cpp, строка 2962](../source/scene/98ae49b43f623c.html#f174)

Удаляет локальное переопределение для значка темы с указанным `name`, ранее добавленное `add_theme_icon_override` или через панель инспектора.

<a id="entry-5af5fd8c599fa8"></a>

### `remove_theme_stylebox_override(name: StringName) → void`

Удаляет локальное переопределение для темы [StyleBox](type-StyleBox.md) с указанным `name`, ранее добавленное `add_theme_stylebox_override` или через панель инспектора.

<a id="entry-46bd417024fe40"></a>

### `request_attention() → void`

[window.cpp, строка 628](../source/scene/98ae49b43f623c.html#f37)

Сообщает ОС, что [Window](type-Window.md) требует внимания. Это выделяет окно каким-либо образом в зависимости от системы, например, оно может мигать на панели задач.

<a id="entry-54f2afc11d6198"></a>

### `reset_size() → void`

[window.cpp, строка 432](../source/scene/98ae49b43f623c.html#f19)

Сбрасывает размер до минимального размера, который является максимальным из `min_size` и (если включен `wrap_controls`) `get_contents_minimum_size`. Это эквивалентно вызову `set_size(Vector2i())` (или любого размера ниже минимального).

<a id="entry-1fa1e51b281e70"></a>

### `set_flag(flag: int, enabled: bool) → void`

[window.cpp, строка 555](../source/scene/98ae49b43f623c.html#f30)

Аргумент `flag` · Перечисление `Window.Flags`

Устанавливает указанный флаг окна.

<a id="entry-4b790cfe76a5e3"></a>

### `set_ime_active(active: bool) → void`

[window.cpp, строка 668](../source/scene/98ae49b43f623c.html#f42)

Если `active` равен `true`, включается собственный системный IME (редактор метода ввода).

<a id="entry-070b1b3017ec49"></a>

### `set_ime_position(position: Vector2i) → void`

[window.cpp, строка 675](../source/scene/98ae49b43f623c.html#f43)

Перемещает IME в указанную позицию.

<a id="entry-54a48827bd3160"></a>

### `set_layout_direction(direction: int) → void`

[window.cpp, строка 3131](../source/scene/98ae49b43f623c.html#f195)

Аргумент `direction` · Перечисление `Window.LayoutDirection`

Устанавливает направление макета и направление написания текста. Для некоторых языков (например, арабского и иврита) необходимы макеты справа налево.

<a id="entry-28e508e85d2e31"></a>

### `set_taskbar_progress_state(state: int) → void`

[window.cpp, строка 642](../source/scene/98ae49b43f623c.html#f39)

Аргумент `state` · Перечисление `DisplayServer.ProgressState`

Устанавливает тип и состояние индикатора выполнения на значке панели задач/док-панели [Window](type-Window.md). См. `DisplayServer.ProgressState` для получения информации о возможных значениях и поведении каждого режима.
**Примечание:** Этот метод реализован только в Windows и macOS.

<a id="entry-9a3b30d126ec2b"></a>

### `set_taskbar_progress_value(value: float) → void`

[window.cpp, строка 635](../source/scene/98ae49b43f623c.html#f38)

Создает индикатор выполнения на значке [Window](type-Window.md) на панели задач/доке, если он отсутствует, и устанавливает прогресс отображения значка.
`value` выступает в качестве относительного процентного значения, диапазон от `0.0` (минимальное) до `1.0` (максимальное).
**Примечание:** Этот метод реализован только в Windows и macOS.

<a id="entry-f88ed569c8cb26"></a>

### `set_unparent_when_invisible(unparent: bool) → void`

[window.cpp, строка 3127](../source/scene/98ae49b43f623c.html#f194)

Если `unparent` равен `true`, окно автоматически теряет родительский статус при переходе в невидимое состояние.
**Примечание:** Обязательно сохраните ссылку на узел, иначе он станет осиротевшим. Вам также нужно вручную вызвать `Node.queue_free`, чтобы освободить окно, если оно не является родительским.

<a id="entry-7011aef17099cf"></a>

### `set_use_font_oversampling(enable: bool) → void`

[window.cpp, строка 3214](../source/scene/98ae49b43f623c.html#f198)

Включает избыточную выборку шрифтов. Это позволяет шрифтам выглядеть лучше при увеличении масштаба.

<a id="entry-b037425d4b3781"></a>

### `show() → void`

[window.cpp, строка 952](../source/scene/98ae49b43f623c.html#f53)

Заставляет [Window](type-Window.md) появиться. Это позволяет взаимодействовать с [Window](type-Window.md) и не изменяет никаких его свойств, кроме видимости (в отличие, например, от `popup`).

<a id="entry-3c3527b4cc28ef"></a>

### `start_drag() → void`

[window.cpp, строка 2403](../source/scene/98ae49b43f623c.html#f131)

Запускает интерактивную операцию перетаскивания в окне, используя текущую позицию мыши. Вызывайте этот метод при обработке нажатия кнопки мыши для имитации события нажатия в заголовке окна. Использование этого метода позволяет окну участвовать в переключении пространства, мозаичном размещении и других системных функциях.

<a id="entry-88755862e15faa"></a>

### `start_resize(edge: int) → void`

[window.cpp, строка 2412](../source/scene/98ae49b43f623c.html#f132)

Аргумент `edge` · Перечисление `DisplayServer.WindowResizeEdge`

Запускает интерактивную операцию изменения размера окна, используя текущую позицию мыши. Вызывайте этот метод при обработке нажатия кнопки мыши для имитации события нажатия на краю окна.

## Свойства

<a id="entry-14b8edf59ccb7d"></a>

### `accessibility_description`

Тип `String` · Запись `set_accessibility_description` · Чтение `get_accessibility_description` · По умолчанию `""`

Удобочитаемое описание узла, которое передается вспомогательным приложениям.

<a id="entry-c26063e247973e"></a>

### `accessibility_name`

Тип `String` · Запись `set_accessibility_name` · Чтение `get_accessibility_name` · По умолчанию `""`

Удобочитаемое имя узла, которое сообщается вспомогательным приложениям.

<a id="entry-9b3c0f2c4b4bee"></a>

### `always_on_top`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, окно будет поверх всех других окон. Не работает, если включен `transient`.

<a id="entry-f0b5966fd2244d"></a>

### `auto_translate`

Тип `bool` · Запись `set_auto_translate` · Чтение `is_auto_translating`

Включает/выключает автоматическую замену текста на переведенную версию в зависимости от текущей локали.

**deprecated** Вместо этого используйте `Node.auto_translate_mode` и `Node.can_auto_translate`.

<a id="entry-e70391eda043e8"></a>

### `borderless`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, окно не будет иметь границ.

<a id="entry-a36214d901fb6d"></a>

### `content_scale_aspect`

Тип `int` · Запись `set_content_scale_aspect` · Чтение `get_content_scale_aspect` · Перечисление `Window.ContentScaleAspect` · По умолчанию `0`

Указывает, как ведет себя аспект содержимого при изменении размера [Window](type-Window.md). Базовый аспект определяется `content_scale_size`.

<a id="entry-fb9fea781511fb"></a>

### `content_scale_factor`

Тип `float` · Запись `set_content_scale_factor` · Чтение `get_content_scale_factor` · По умолчанию `1.0`

Указывает базовый масштаб содержимого [Window](type-Window.md), когда его `size` равен `content_scale_size`. См. также `Viewport.get_stretch_transform`.

<a id="entry-758bc4847076ef"></a>

### `content_scale_mode`

Тип `int` · Запись `set_content_scale_mode` · Чтение `get_content_scale_mode` · Перечисление `Window.ContentScaleMode` · По умолчанию `0`

Указывает, как масштабируется содержимое при изменении размера [Window](type-Window.md).

<a id="entry-d09412299b5ead"></a>

### `content_scale_size`

Тип `Vector2i` · Запись `set_content_scale_size` · Чтение `get_content_scale_size` · По умолчанию `Vector2i(0, 0)`

Базовый размер содержимого в «виртуальных» пикселях. Не следует путать с параметром `size`, который задает фактический физический размер окна в пикселях. Если значение больше `0`, а параметр `content_scale_mode` имеет значение, отличное от `CONTENT_SCALE_MODE_DISABLED`, содержимое [Window](type-Window.md) будет масштабироваться при изменении размера окна. Более высокие значения сделают содержимое *меньше*, так как оно сможет вместить большую часть проекта в поле зрения. Для корневого [Window](type-Window.md) это значение по умолчанию соответствует параметрам `ProjectSettings.display/window/size/viewport_width` и `ProjectSettings.display/window/size/viewport_height`.
Например, при использовании `CONTENT_SCALE_MODE_CANVAS_ITEMS` и `content_scale_size`, установленного на `Vector2i(1280, 720)`, использование размера окна `2560×1440` приведет к тому, что 2D-элементы будут отображаться вдвое больше исходного размера, поскольку содержимое масштабируется в 2,0 раза (`2560,0 / 1280,0 = 2,0`, `1440,0 / 720,0 = 2,0`).
Подробнее см. [раздел «Базовый размер» документации по множественным разрешениям](../manual/tutorials/rendering/multiple_resolutions.html#base-size).

<a id="entry-8b543069532c16"></a>

### `content_scale_stretch`

Тип `int` · Запись `set_content_scale_stretch` · Чтение `get_content_scale_stretch` · Перечисление `Window.ContentScaleStretch` · По умолчанию `0`

Политика, используемая для определения окончательного масштабного коэффициента для 2D-элементов. Это влияет на то, как применяется `content_scale_factor`, в дополнение к автоматическому масштабному коэффициенту, определяемому `content_scale_size`.

<a id="entry-5913b0326a4fef"></a>

### `current_screen`

Тип `int` · Запись `set_current_screen` · Чтение `get_current_screen`

Экран, на котором в данный момент находится окно.

<a id="entry-4dd5986cbd2086"></a>

### `exclude_from_capture`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, [Window](type-Window.md) исключается из снимков экрана, сделанных с помощью `DisplayServer.screen_get_image`, `DisplayServer.screen_get_image_rect` и `DisplayServer.screen_get_pixel`.
**Примечание:** Это свойство реализовано в macOS и Windows.
**Примечание:** Включение этого параметра предотвратит захват изображения окна стандартными методами создания снимков экрана, но **НЕ** гарантирует, что другие приложения не смогут сделать снимок. Это не следует использовать в качестве DRM или меры безопасности.

<a id="entry-8c5a79173be912"></a>

### `exclusive`

Тип `bool` · Запись `set_exclusive` · Чтение `is_exclusive` · По умолчанию `false`

Если `true`, [Window](type-Window.md) будет в монопольном режиме. Монопольный режим всегда находится поверх родительского окна и блокирует весь ввод, идущий в родительское [Window](type-Window.md).
Для работы необходимо включить `transient`.

<a id="entry-8367952de9c8ab"></a>

### `extend_to_title`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, содержимое [Window](type-Window.md) расширяется до полного размера окна, строка заголовка окна становится прозрачной.
**Примечание:** Это свойство реализовано только в macOS.
** Примечание:** Это свойство работает только в Windows.

<a id="entry-7785cd188ae604"></a>

### `force_native`

Тип `bool` · Запись `set_force_native` · Чтение `get_force_native` · По умолчанию `false`

Если `true`, будет использоваться собственное окно независимо от родительского окна просмотра и настроек проекта.

<a id="entry-b72556eaa6ebc0"></a>

### `hdr_output_requested`

Тип `bool` · Запись `set_hdr_output_requested` · Чтение `is_hdr_output_requested` · По умолчанию `false`

Если `true`, запрашивает вывод HDR для [Window](type-Window.md), с откатом к SDR, если не поддерживается, и автоматически переключается между HDR и SDR при перемещении окна между экранами, изменении возможностей экрана или изменении системных настроек. Это внутренне принудительно включает `Viewport.use_hdr_2d` на основном [Viewport](type-Viewport.md). Все остальные [SubViewport](type-SubViewport.md) этого [Window](type-Window.md) должны иметь включённое свойство `Viewport.use_hdr_2d` для вывода HDR.

<a id="entry-1fa86a34659a08"></a>

### `initial_position`

Тип `int` · Запись `set_initial_position` · Чтение `get_initial_position` · Перечисление `Window.WindowInitialPosition` · По умолчанию `0`

Указывает начальный тип положения для [Window](type-Window.md).

<a id="entry-55cb36ebda6996"></a>

### `keep_title_visible`

Тип `bool` · Запись `set_keep_title_visible` · Чтение `get_keep_title_visible` · По умолчанию `false`

Если `true`, ширина [Window](type-Window.md) увеличивается, чтобы текст заголовка был полностью виден.

<a id="entry-ba79505986ae6d"></a>

### `max_size`

Тип `Vector2i` · Запись `set_max_size` · Чтение `get_max_size` · По умолчанию `Vector2i(0, 0)`

Если не равно нулю, [Window](type-Window.md) не может быть изменено, чтобы стать больше этого размера.
**Примечание:** Это свойство будет игнорироваться, если значение меньше, чем `min_size`.

<a id="entry-85fef52ab7b465"></a>

### `maximize_disabled`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, кнопка разворачивания [Window](type-Window.md) отключена.
**Примечание:** Если отключены обе кнопки — сворачивания и разворачивания, — кнопки полностью скрыты, и видна только кнопка закрытия.
**Примечание:** Это свойство реализовано только в macOS и Windows.

<a id="entry-108633d1ca22ba"></a>

### `min_size`

Тип `Vector2i` · Запись `set_min_size` · Чтение `get_min_size` · По умолчанию `Vector2i(0, 0)`

Если не равно нулю, [Window](type-Window.md) нельзя изменить, чтобы он стал меньше этого размера.
**Примечание:** Это свойство будет игнорироваться в пользу `get_contents_minimum_size`, если `wrap_controls` включен и его размер больше.

<a id="entry-4b12d77b05b920"></a>

### `minimize_disabled`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, кнопка сворачивания [Window](type-Window.md) отключена.
**Примечание:** Если отключены обе кнопки сворачивания и разворачивания, кнопки полностью скрыты, и видна только кнопка закрытия.
**Примечание:** Это свойство реализовано только в macOS и Windows.

<a id="entry-4f301d4582646f"></a>

### `mode`

Тип `int` · Запись `set_mode` · Чтение `get_mode` · Перечисление `Window.Mode` · По умолчанию `0`

Устанавливает текущий режим окна.
**Примечание:** Полноэкранный режим не является исключительным полноэкранным режимом в Windows и Linux.
**Примечание:** Этот метод работает только с собственными окнами, т. е. главным окном и производными от [Window](type-Window.md) узлами, когда `Viewport.gui_embed_subwindows` отключен в главном окне просмотра.

<a id="entry-d5d4c753329147"></a>

### `mouse_passthrough`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, все события, связанные с мышью, будут передаваться в основное окно того же приложения. Смотрите также `mouse_passthrough_polygon`.
**Примечание:** Это свойство реализовано в Linux (X11), macOS и Windows.
** Примечание:** Это свойство работает только в операционной системе Windows.

<a id="entry-926ad7e4f9a682"></a>

### `mouse_passthrough_polygon`

Тип `PackedVector2Array` · Запись `set_mouse_passthrough_polygon` · Чтение `get_mouse_passthrough_polygon` · По умолчанию `PackedVector2Array()`

Устанавливает многоугольную область окна, которая принимает события мыши. События мыши за пределами области будут пропущены.
Передача пустого массива отключит поддержку сквозной передачи (все события мыши будут перехвачены окном, что является поведением по умолчанию).



```gdscript
# Задайте регион, используя узел Path2D.
$Window.mouse_passthrough_polygon = $Path2D.curve.get_baked_points()

# Установить регион, используя узел Polygon2D.
$Window.mouse_passthrough_polygon = $Polygon2D.polygon

# сбросить регион по умолчанию.
$Window.mouse_passthrough_polygon = []
```




```csharp
// Задайте регион, используя узел Path2D.
GetNode<Window>("Window").MousePassthroughPolygon = GetNode<Path2D>("Path2D").Curve.GetBakedPoints();

// Установить регион, используя узел Polygon2D.
GetNode<Window>("Window").MousePassthroughPolygon = GetNode<Polygon2D>("Polygon2D").Polygon;

// сбросить регион по умолчанию
GetNode<Window>("Window").MousePassthroughPolygon = [];
```



**Примечание:** Это свойство игнорируется, если `mouse_passthrough` установлен в `true`.
**Примечание:** В Windows часть окна, которая находится за пределами области, не отрисовывается, тогда как в Linux (X11) и macOS — отрисовывается.
**Примечание:** Это свойство реализовано в Linux (X11), macOS и Windows.

<a id="entry-c8204ff184e2ab"></a>

### `nonclient_area`

Тип `Rect2i` · Запись `set_nonclient_area` · Чтение `get_nonclient_area` · По умолчанию `Rect2i(0, 0, 0, 0)`

Если задано, определяет область пользовательского оформления окна, которая будет получать ввод с мыши, даже если обычный ввод в окно заблокирован (например, когда у него открыт дочерний элемент, не имеющий отношения к основному окну). См. также `nonclient_window_input`.

<a id="entry-f3954f4c4bc168"></a>

### `popup_window`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, [Window](type-Window.md) будет считаться всплывающим. Всплывающие окна — это подокна, которые не отображаются как отдельные окна в списке окон системного менеджера окон и будут отправлять запрос на закрытие при щелчке по чему-либо за их пределами (если не включено `exclusive`).

<a id="entry-9e478ba9031eb4"></a>

### `popup_wm_hint`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, [Window](type-Window.md) будет сигнализировать оконному менеджеру, что оно должно быть «всплывающим» окном, определяемым реализацией (обычно плавающим, безрамочным, неразворачиваемым и неподвижным дочерним окном).

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2i` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector2i(0, 0)`

Положение окна в пикселях.
Если `ProjectSettings.display/window/subwindows/embed_subwindows` равно `false`, положение указывается в абсолютных координатах экрана. Обычно это относится к плагинам редактора. Если параметр равен `true`, положение окна указывается в координатах его родительского [Viewport](type-Viewport.md).
**Примечание:** Это свойство работает, только если `initial_position` равно `WINDOW_INITIAL_POSITION_ABSOLUTE`.

<a id="entry-ec86f146cc1529"></a>

### `sharp_corners`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, [Window](type-Window.md) переопределит стиль окна ОС для отображения острых углов.
**Примечание:** Это свойство реализовано только в Windows (11).
**Примечание:** Это свойство работает только с нативными окнами.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2i` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2i(100, 100)`

Размер окна в пикселях. См. также `content_scale_size`, который не задает физический размер окна, но влияет на то, как работает масштабирование относительно текущего `content_scale_mode`.

<a id="entry-c8bd26b62b2b99"></a>

### `theme`

Тип `Theme` · Запись `set_theme` · Чтение `get_theme`

Ресурс [Theme](type-Theme.md), который использует этот узел и все его дочерние элементы [Control](type-Control.md) и [Window](type-Window.md). Если дочерний узел имеет свой собственный набор ресурсов [Theme](type-Theme.md), элементы темы объединяются с определениями дочернего элемента, имеющими более высокий приоритет.
**Примечание:** Стили [Window](type-Window.md) не будут иметь никакого эффекта, если окно не встроено.

<a id="entry-b012f48dccb33e"></a>

### `theme_type_variation`

Тип `StringName` · Запись `set_theme_type_variation` · Чтение `get_theme_type_variation` · По умолчанию `&""`

Имя вариации типа темы, используемой этим [Window](type-Window.md) для поиска собственных элементов темы. См. `Control.theme_type_variation` для получения более подробной информации.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · По умолчанию `""`

Заголовок окна. Если [Window](type-Window.md) является собственным, стили заголовка, заданные в [Theme](type-Theme.md), не будут иметь никакого эффекта.

<a id="entry-63ef96043342f7"></a>

### `transient`

Тип `bool` · Запись `set_transient` · Чтение `is_transient` · По умолчанию `false`

Если `true`, [Window](type-Window.md) является переходным, т. е. оно считается дочерним элементом другого [Window](type-Window.md). Переходное окно будет уничтожено вместе со своим переходным родителем и вернет фокус родителю при закрытии. Переходное окно отображается поверх неисключительного полноэкранного родительского окна. Переходные окна не могут переходить в полноэкранный режим.
Обратите внимание, что поведение может отличаться в зависимости от платформы.

<a id="entry-16d0fd2376421c"></a>

### `transient_to_focused`

Тип `bool` · Запись `set_transient_to_focused` · Чтение `is_transient_to_focused` · По умолчанию `false`

Если `true`, а [Window](type-Window.md) — `transient`, это окно (в момент, когда становится видимым) станет переходным к текущему окну, находящемуся в фокусе, а не к непосредственному родительскому окну в иерархии. Обратите внимание, что переходный родитель назначается в момент, когда это окно становится видимым, поэтому его последующее изменение не оказывает никакого эффекта, пока не будет показано снова.

<a id="entry-2c4ac7cf3de367"></a>

### `transparent`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, фон [Window](type-Window.md) может быть прозрачным. Лучше всего использовать это со встроенными окнами.
**Примечание:** Поддержка прозрачности реализована в Linux, macOS и Windows, но доступность может зависеть от драйвера графического процессора, диспетчера отображения и возможностей композитора.
**Примечание:** Это свойство не имеет эффекта, если `ProjectSettings.display/window/per_pixel_transparency/allowed` установлено в `false`.

<a id="entry-75af34547bafa3"></a>

### `unfocusable`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, [Window](type-Window.md) не может быть сфокусирован и с ним нельзя взаимодействовать. Он все еще может быть видимым.

<a id="entry-dcd946a48c14d0"></a>

### `unresizable`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, размер окна изменить нельзя.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `is_visible` · По умолчанию `true`

Если `true`, окно видимо.

<a id="entry-a592c89dffb8f0"></a>

### `wrap_controls`

Тип `bool` · Запись `set_wrap_controls` · Чтение `is_wrapping_controls` · По умолчанию `false`

Если `true`, размер окна будет автоматически обновляться при добавлении или удалении дочернего узла, игнорируя `min_size`, если новый размер больше.
Если `false`, то вам необходимо вручную вызвать `child_controls_changed`.

## Элементы темы

<a id="entry-db18f960216df3"></a>

### `title_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цвет текста заголовка.

<a id="entry-10672def66be13"></a>

### `title_outline_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Цвет контура текста заголовка.

<a id="entry-6a4e1745de4aea"></a>

### `close_h_offset`

Категория темы `constant` · Тип `int` · По умолчанию `18`

Горизонтальное смещение положения кнопки закрытия относительно конца строки заголовка в сторону начала строки заголовка.

<a id="entry-5706e2b809fb07"></a>

### `close_v_offset`

Категория темы `constant` · Тип `int` · По умолчанию `24`

Смещение вертикального положения кнопки закрытия относительно нижней части строки заголовка по направлению к верхней части строки заголовка.

<a id="entry-32ed44c822e6af"></a>

### `resize_margin`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Определяет внешнее поле, за которое можно захватить границу окна мышью и изменить ее размер.

<a id="entry-e228aa844f6c7f"></a>

### `title_height`

Категория темы `constant` · Тип `int` · По умолчанию `36`

Высота строки заголовка.

<a id="entry-2301144cf4aefe"></a>

### `title_outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура заголовка.

<a id="entry-481668b783fcae"></a>

### `title_font`

Категория темы `font` · Тип `Font`

Шрифт, используемый для заголовка.

<a id="entry-15f64f88f2c495"></a>

### `title_font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта заголовка.

<a id="entry-2562fcbe0c6ea9"></a>

### `close`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки закрытия.

<a id="entry-97b4c4dee1ce29"></a>

### `close_pressed`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки закрытия при нажатии.

<a id="entry-b100919ae68e80"></a>

### `embedded_border`

Категория темы `style` · Тип `StyleBox`

Стиль фона, используемый при внедрении [Window](type-Window.md). Обратите внимание, что он рисуется только под содержимым окна, за исключением заголовка. Для правильных границ и стиля заголовка можно использовать свойства `expand_margin_*` [StyleBoxFlat](type-StyleBoxFlat.md).
**Примечание:** Фон содержимого не будет виден, если не включен параметр `transparent`.

<a id="entry-5b0c4a0dab48d0"></a>

### `embedded_unfocused_border`

Категория темы `style` · Тип `StyleBox`

Стиль фона, используемый, когда [Window](type-Window.md) встроено и не сфокусировано.

## Сигналы

<a id="entry-d9c8ec2e3604e9"></a>

### `about_to_popup()`

Вызывается сразу после вызова `popup`, до того, как появится [Window](type-Window.md) или произойдет что-либо еще.

<a id="entry-829a01ee0770e1"></a>

### `close_requested()`

Выдается при нажатии кнопки закрытия [Window](type-Window.md), или когда `popup_window` включен и пользователь щелкает за пределами окна.
Этот сигнал можно использовать для обработки закрытия окна, например, подключив его к `hide`.

<a id="entry-6f678dd8395304"></a>

### `dpi_changed()`

Выдается, когда DPI [Window](type-Window.md) изменяется в результате изменений на уровне ОС (например, перемещение окна с дисплея Retina на дисплей с более низким разрешением).
**Примечание:** Реализовано только в macOS и Linux (Wayland).

<a id="entry-685d76a1fc8497"></a>

### `files_dropped(files: PackedStringArray)`

Выдается при перетаскивании файлов из файлового менеджера ОС в окно игры. Аргумент — список путей к файлам.


```
func _ready():
	get_window().files_dropped.connect(on_files_dropped)

func on_files_dropped(files):
	print(files)
```


**Примечание:** Этот сигнал работает только с собственными окнами, т. е. главным окном и производными от [Window](type-Window.md) узла, и когда `Viewport.gui_embed_subwindows` отключен в главном окне просмотра.

<a id="entry-637c2f654ded47"></a>

### `focus_entered()`

Вызывается, когда [Window](type-Window.md) получает фокус.

<a id="entry-f28d40f8b33a5b"></a>

### `focus_exited()`

Возникает, когда [Window](type-Window.md) теряет фокус.

<a id="entry-a6f7f097d1237a"></a>

### `go_back_requested()`

Вызывается при отправке запроса на возврат (например, при нажатии кнопки "Назад" на Android), сразу после `Node.NOTIFICATION_WM_GO_BACK_REQUEST`.

<a id="entry-514c79594df1d8"></a>

### `mouse_entered()`

Вызывается, когда курсор мыши попадает в видимую область [Window](type-Window.md), которая не перекрыта другими [Control](type-Control.md) или окнами, при условии, что его `Viewport.gui_disable_input` имеет значение `false` и независимо от того, находится ли он в данный момент в фокусе или нет.

<a id="entry-ce0c850cc7e6b2"></a>

### `mouse_exited()`

Вызывается, когда курсор мыши покидает видимую область [Window](type-Window.md), которая не перекрыта другими [Control](type-Control.md) или окнами, при условии, что его `Viewport.gui_disable_input` имеет значение `false` и независимо от того, находится ли он в данный момент в фокусе или нет.

<a id="entry-d403d04f35af1a"></a>

### `nonclient_window_input(event: InputEvent)`

Событие генерируется при получении события мыши пользовательской областью оформления, определенной параметром `nonclient_area`, и блокировке обычного ввода в окно (например, когда в нем открыт эксклюзивный дочерний элемент). Позиция `event` указана в системе координат встраиваемого элемента.

<a id="entry-47d39d23827993"></a>

### `output_max_linear_value_changed(output_max_linear_value: float)`

Испускается, когда максимальное линейное значение вывода, возвращаемое `Window.get_output_max_linear_value`, изменилось. Это происходит при включении или отключении вывода HDR и при изменении любых значений яркости вывода HDR окна, например, когда игрок изменяет настройки яркости экрана или перемещает окно на другой экран. `output_max_linear_value` — новое значение.

<a id="entry-5e2303b90d6bc6"></a>

### `theme_changed()`

Вызывается при отправке уведомления `NOTIFICATION_THEME_CHANGED`.

<a id="entry-fa2c942c9c3af4"></a>

### `title_changed()`

Выдается при изменении текста заголовка окна.

<a id="entry-190a994305425e"></a>

### `titlebar_changed()`

Генерируется при изменении оформления заголовка окна, например, при входе/выходе окна macOS из полноэкранного режима или при изменении флага расширения до заголовка.

<a id="entry-f87590c59f05de"></a>

### `visibility_changed()`

Выдается, когда [Window](type-Window.md) становится видимым или исчезает.

<a id="entry-2fa43f810898ea"></a>

### `window_input(event: InputEvent)`

Генерируется, когда [Window](type-Window.md) в данный момент сфокусировано и принимает какие-либо входные данные, передавая полученное событие в качестве аргумента. Положение события, если оно присутствует, находится в системе координат внедренца.

## Константы и перечисления

<a id="entry-6038318353f188"></a>

### `NOTIFICATION_VISIBILITY_CHANGED`

Значение `30`

Испускается при изменении видимости [Window](type-Window.md), непосредственно перед `visibility_changed`.

<a id="entry-33595ceb0bec86"></a>

### `NOTIFICATION_THEME_CHANGED`

Значение `32`

Отправляется, когда узлу необходимо обновить элементы своей темы. Это происходит в одном из следующих случаев:
- Свойство `theme` изменено на этом узле или любом из его предков.
- Свойство `theme_type_variation` изменено на этом узле.
- Узел входит в дерево сцен.
**Примечание:** В качестве оптимизации это уведомление не будет отправлено из-за изменений, которые происходят, когда этот узел находится за пределами дерева сцен. Вместо этого все обновления элементов темы могут быть применены сразу, когда узел входит в дерево сцены.

<a id="entry-a244f6bffd2744"></a>

### `MODE_WINDOWED`

Значение `0` · Перечисление `Mode`

Оконный режим, т. е. [Window](type-Window.md) не занимает весь экран (если не установлен размер экрана).

<a id="entry-38417af218fd8b"></a>

### `MODE_MINIMIZED`

Значение `1` · Перечисление `Mode`

Режим минимизированного окна, т.е. [Window](type-Window.md) не отображается и недоступно в списке окон оконного менеджера. Обычно происходит при нажатии кнопки минимизации.

<a id="entry-cdff6f04459aaf"></a>

### `MODE_MAXIMIZED`

Значение `2` · Перечисление `Mode`

Режим развернутого окна, т. е. [Window](type-Window.md) займет всю область экрана, кроме панели задач, и по-прежнему будет отображать ее границы. Обычно это происходит при нажатии кнопки развертывания.

<a id="entry-068cdd4c0bc3dd"></a>

### `MODE_FULLSCREEN`

Значение `3` · Перечисление `Mode`

Полноэкранный режим с полной поддержкой многооконности.
Полноэкранное окно охватывает всю область отображения экрана и не имеет украшений. Видеорежим дисплея не изменяется.
**На Android:** Это включает режим погружения.
**На macOS:** Новый рабочий стол используется для отображения запущенного проекта.
**Примечание:** Независимо от платформы, включение полноэкранного режима изменит размер окна в соответствии с размером монитора. Поэтому убедитесь, что ваш проект поддерживает [несколько разрешений](../manual/tutorials/rendering/multiple_resolutions.html) при включении полноэкранного режима.

<a id="entry-c09f1ff5c51707"></a>

### `MODE_EXCLUSIVE_FULLSCREEN`

Значение `4` · Перечисление `Mode`

Однооконный полноэкранный режим. Этот режим менее нагружает систему, но на данном экране одновременно может быть открыто только одно окно (открытие дочернего окна или переключение приложений запускает полноэкранный переход).
Полноэкранное окно занимает всю область экрана без рамки или декоративных элементов. Видеорежим дисплея не изменяется.
**Примечание:** Этот режим может не работать с программами для записи экрана.
**На Android:** Это включает режим погружения.
**На Windows:** В зависимости от видеодрайвера, полноэкранный переход может привести к кратковременному потемнению экрана.
**На macOS:** Для отображения запущенного проекта используется новый рабочий стол. Эксклюзивный полноэкранный режим предотвращает отображение Dock и меню при наведении указателя мыши на край экрана.
**На Linux (X11):** Эксклюзивный полноэкранный режим обходит композитора. 
**В Linux (Wayland):** Эквивалентно `MODE_FULLSCREEN`.
**Примечание:** Независимо от платформы, включение полноэкранного режима изменит размер окна в соответствии с размером монитора. Поэтому убедитесь, что ваш проект поддерживает [множественные разрешения](../manual/tutorials/rendering/multiple_resolutions.html) при включении полноэкранного режима.

<a id="entry-bfb92fd2b313ac"></a>

### `FLAG_RESIZE_DISABLED`

Значение `0` · Перечисление `Flags`

Размер окна нельзя изменить, перетаскивая его ручку изменения размера. По-прежнему можно изменить размер окна, используя `size`. Этот флаг игнорируется для полноэкранных окон. Устанавливается с помощью `unresizable`.
**Примечание:** Этот флаг реализован на Linux (X11), macOS, Windows и во встроенных окнах.

<a id="entry-c490fef248897c"></a>

### `FLAG_BORDERLESS`

Значение `1` · Перечисление `Flags`

Окно не имеет встроенной строки заголовка и других украшений. Этот флаг игнорируется для полноэкранных окон. Устанавливается с помощью `borderless`.
**Примечание:** Этот флаг реализован на Linux (X11/Wayland), macOS, Windows и во встроенных окнах.

<a id="entry-b6847b58eacfc9"></a>

### `FLAG_ALWAYS_ON_TOP`

Значение `2` · Перечисление `Flags`

Окно плавает поверх всех остальных окон. Этот флаг игнорируется для полноэкранных окон. Устанавливается с помощью `always_on_top`.
**Примечание:** Этот флаг реализован на Linux (X11), macOS, Windows и во встроенных окнах.

<a id="entry-e429bed3293475"></a>

### `FLAG_TRANSPARENT`

Значение `3` · Перечисление `Flags`

Фон окна может быть прозрачным. Задается с помощью `transparent`.
**Примечание:** Этот флаг не действует, если `ProjectSettings.display/window/per_pixel_transparency/allowed` или для окна `Viewport.transparent_bg` установлено значение `false`.
**Примечание:** Поддержка прозрачности реализована на Linux (X11/Wayland), macOS, Windows и во встроенных окнах.

<a id="entry-f6084e1072f61a"></a>

### `FLAG_NO_FOCUS`

Значение `4` · Перечисление `Flags`

Окно не может быть сфокусировано. Окно без фокуса будет игнорировать весь ввод, кроме щелчков мыши. Устанавливается с помощью `unfocusable`.
**Примечание:** Этот флаг реализован на Linux (X11), macOS, Windows и во встроенных окнах.

<a id="entry-44e72657b2e78a"></a>

### `FLAG_POPUP`

Значение `5` · Перечисление `Flags`

Окно является частью меню или раскрывающегося списка [OptionButton](type-OptionButton.md). Этот флаг нельзя изменить, когда окно видимо. Активное всплывающее окно будет единолично получать весь ввод, не перехватывая фокус у родительского элемента. Всплывающие окна автоматически закрываются, когда пользователь нажимает за их пределами или когда приложение переключается. У всплывающего окна должен быть установлен временный родительский элемент (см. `transient`).
**Примечание:** Этот флаг реализован на Linux (X11/Wayland), macOS, Windows и во встроенных окнах [Popup](type-Popup.md).

<a id="entry-6fd43a80c30cc1"></a>

### `FLAG_EXTEND_TO_TITLE`

Значение `6` · Перечисление `Flags`

Содержимое окна расширяется до полного размера окна. В отличие от окна без границ, рамка остаётся нетронутой и может использоваться для изменения размера окна, строка заголовка прозрачна, но содержит кнопки свернуть/развернуть/закрыть. Устанавливается с помощью `extend_to_title`.
**Примечание:** Этот флаг не действует во встроенных окнах.
**Примечание:** Этот флаг реализован только в macOS.

<a id="entry-74b689cdb12daf"></a>

### `FLAG_MOUSE_PASSTHROUGH`

Значение `7` · Перечисление `Flags`

Все события мыши передаются в базовое окно того же приложения.
**Примечание:** Этот флаг не действует во встроенных окнах.
**Примечание:** Этот флаг реализован на Linux (X11), macOS, Windows.

<a id="entry-bbc98092b6401f"></a>

### `FLAG_SHARP_CORNERS`

Значение `8` · Перечисление `Flags`

Стиль окна переопределен, что приводит к появлению острых углов.
**Примечание:** Этот флаг не действует во встроенных окнах.
**Примечание:** Этот флаг реализован только в Windows (11).

<a id="entry-472e7177feef99"></a>

### `FLAG_EXCLUDE_FROM_CAPTURE`

Значение `9` · Перечисление `Flags`

Окно Windows не учитывается при создании снимков экрана с помощью `DisplayServer.screen_get_image`, `DisplayServer.screen_get_image_rect` и `DisplayServer.screen_get_pixel`.
**Примечание:** Этот флаг не действует во встроенных окнах.
**Примечание:** Этот флаг реализован в macOS и Windows (10, 20H1).
**Примечание:** Установка этого флага предотвратит захват изображения окна стандартными методами, но **НЕ** гарантирует, что другие приложения не смогут сделать снимок. Его не следует использовать в качестве DRM-защиты или меры безопасности.

<a id="entry-9a5b6fff0252e1"></a>

### `FLAG_POPUP_WM_HINT`

Значение `10` · Перечисление `Flags`

Сообщает оконному менеджеру, что это окно должно быть определённым реализацией «всплывающим» окном (обычно плавающим, без рамок, неразворачиваемым и неподвижным дочерним окном).
**Примечание:** Этот флаг не действует во встроенных окнах.
**Примечание:** Этот флаг реализован на Linux (Wayland).

<a id="entry-c9d6d037bc4587"></a>

### `FLAG_MINIMIZE_DISABLED`

Значение `11` · Перечисление `Flags`

Кнопка свёртывания окна отключена.
**Примечание:** Этот флаг не действует во встроенных окнах.
**Примечание:** Этот флаг реализован на Linux (X11), macOS и Windows.

<a id="entry-665dca28153cb7"></a>

### `FLAG_MAXIMIZE_DISABLED`

Значение `12` · Перечисление `Flags`

Кнопка развёртывания окна отключена.
**Примечание:** Этот флаг не действует во встроенных окнах.
**Примечание:** Этот флаг реализован на Linux (X11), macOS и Windows.

<a id="entry-cb1d698966d0d3"></a>

### `FLAG_MAX`

Значение `13` · Перечисление `Flags`

Максимальное значение `Flags`.

<a id="entry-6cacb2286bba4a"></a>

### `CONTENT_SCALE_MODE_DISABLED`

Значение `0` · Перечисление `ContentScaleMode`

Содержимое не будет масштабироваться в соответствии с размером [Window](type-Window.md) (`content_scale_size` игнорируется).

<a id="entry-ef75d34d86d097"></a>

### `CONTENT_SCALE_MODE_CANVAS_ITEMS`

Значение `1` · Перечисление `ContentScaleMode`

Содержимое будет отображаться в целевом размере. Это более затратно по производительности, чем `CONTENT_SCALE_MODE_VIEWPORT`, но обеспечивает лучшие результаты.

<a id="entry-3439119091c38d"></a>

### `CONTENT_SCALE_MODE_VIEWPORT`

Значение `2` · Перечисление `ContentScaleMode`

Содержимое будет отображено в базовом размере, а затем масштабировано до целевого размера. Более производительно, чем `CONTENT_SCALE_MODE_CANVAS_ITEMS`, но приводит к пикселизации изображения.

<a id="entry-c2719b571320b1"></a>

### `CONTENT_SCALE_ASPECT_IGNORE`

Значение `0` · Перечисление `ContentScaleAspect`

Аспект будет проигнорирован. Масштабирование просто растянет содержимое в соответствии с целевым размером.

<a id="entry-263ff10f29d8d9"></a>

### `CONTENT_SCALE_ASPECT_KEEP`

Значение `1` · Перечисление `ContentScaleAspect`

Формат содержимого будет сохранен. Если целевой размер отличается от базового, изображение будет отцентрировано, а с левой и правой сторон появятся черные полосы.

<a id="entry-e5d092460be12d"></a>

### `CONTENT_SCALE_ASPECT_KEEP_WIDTH`

Значение `2` · Перечисление `ContentScaleAspect`

Содержимое можно развернуть по вертикали. Масштабирование по горизонтали приведет к сохранению соотношения ширины, а затем черных полос с левой и правой сторон.

<a id="entry-abce7f41537330"></a>

### `CONTENT_SCALE_ASPECT_KEEP_HEIGHT`

Значение `3` · Перечисление `ContentScaleAspect`

Содержимое можно развернуть по горизонтали. Масштабирование по вертикали приведет к сохранению соотношения высот, а затем черных полос сверху и снизу.

<a id="entry-3b93434720544c"></a>

### `CONTENT_SCALE_ASPECT_EXPAND`

Значение `4` · Перечисление `ContentScaleAspect`

Формат содержимого будет сохранен. Если целевой размер отличается от базового, содержимое останется в верхнем левом углу и добавит дополнительную видимую область в растянутом пространстве.

<a id="entry-7a8675e10cce3a"></a>

### `CONTENT_SCALE_STRETCH_FRACTIONAL`

Значение `0` · Перечисление `ContentScaleStretch`

Содержимое будет растянуто в соответствии с дробным коэффициентом. Это заполняет все доступное пространство в окне, но допускает "колебание пикселя" из-за неравномерного масштабирования пикселей.

<a id="entry-6b82f2e63ae172"></a>

### `CONTENT_SCALE_STRETCH_INTEGER`

Значение `1` · Перечисление `ContentScaleStretch`

Содержимое будет растянуто только в соответствии с целым коэффициентом, сохраняя четкие пиксели. В зависимости от размера окна по краям окна может быть виден черный фон.

<a id="entry-d739ca353f6bdd"></a>

### `LAYOUT_DIRECTION_INHERITED`

Значение `0` · Перечисление `LayoutDirection`

Автоматическое направление компоновки, определяемое по направлению компоновки родительского окна.

<a id="entry-a5c273ba91cd82"></a>

### `LAYOUT_DIRECTION_APPLICATION_LOCALE`

Значение `1` · Перечисление `LayoutDirection`

Автоматическое направление макета, определяемое на основе текущей локали.

<a id="entry-600a1d70a2d02b"></a>

### `LAYOUT_DIRECTION_LTR`

Значение `2` · Перечисление `LayoutDirection`

Направление макета слева направо.

<a id="entry-8c84f7a3a62604"></a>

### `LAYOUT_DIRECTION_RTL`

Значение `3` · Перечисление `LayoutDirection`

Направление раскладки справа налево.

<a id="entry-fa6dcb9ecac04e"></a>

### `LAYOUT_DIRECTION_SYSTEM_LOCALE`

Значение `4` · Перечисление `LayoutDirection`

Автоматическое направление макета, определяемое на основе локали системы.

<a id="entry-b3a23efdfc98fe"></a>

### `LAYOUT_DIRECTION_MAX`

Значение `5` · Перечисление `LayoutDirection`

Представляет размер перечисления `LayoutDirection`.

<a id="entry-8d3be5a7a935e4"></a>

### `LAYOUT_DIRECTION_LOCALE`

Значение `1` · Перечисление `LayoutDirection`

**deprecated** Вместо этого используйте `LAYOUT_DIRECTION_APPLICATION_LOCALE`.

<a id="entry-06f82149c81c23"></a>

### `WINDOW_INITIAL_POSITION_ABSOLUTE`

Значение `0` · Перечисление `WindowInitialPosition`

Начальное положение окна определяется `position`.

<a id="entry-d0c07ad1263d2c"></a>

### `WINDOW_INITIAL_POSITION_CENTER_PRIMARY_SCREEN`

Значение `1` · Перечисление `WindowInitialPosition`

Начальное положение окна — центр основного экрана.

<a id="entry-6b0c7ea3892c3f"></a>

### `WINDOW_INITIAL_POSITION_CENTER_MAIN_WINDOW_SCREEN`

Значение `2` · Перечисление `WindowInitialPosition`

Начальное положение окна — центр экрана главного окна.

<a id="entry-f37044356b9ca3"></a>

### `WINDOW_INITIAL_POSITION_CENTER_OTHER_SCREEN`

Значение `3` · Перечисление `WindowInitialPosition`

Начальная позиция окна - это центр экрана `current_screen`.

<a id="entry-803f50ddfa3a02"></a>

### `WINDOW_INITIAL_POSITION_CENTER_SCREEN_WITH_MOUSE_FOCUS`

Значение `4` · Перечисление `WindowInitialPosition`

Начальным положением окна является центр экрана, на котором находится указатель мыши.

<a id="entry-0bdbfaf80cb80f"></a>

### `WINDOW_INITIAL_POSITION_CENTER_SCREEN_WITH_KEYBOARD_FOCUS`

Значение `5` · Перечисление `WindowInitialPosition`

Начальное положение окна - это центр экрана, содержащий окно с фокусом клавиатуры.

## Дополнительные методы в дампе Windows

<a id="entry-7efff8fb9d0e4d"></a>

### `set_title(title: String) → void`

[window.cpp, строка 314](../source/scene/98ae49b43f623c.html#f6)

Записывает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6c759ba4d234c"></a>

### `get_title() → String`

[window.cpp, строка 323](../source/scene/98ae49b43f623c.html#f7)

Возвращает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-36e76233daef4a"></a>

### `set_initial_position(initial_position: enum::Window.WindowInitialPosition) → void`

[window.cpp, строка 343](../source/scene/98ae49b43f623c.html#f10)

Записывает значение свойства `initial_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16cd8e2ea1e912"></a>

### `get_initial_position() → enum::Window.WindowInitialPosition`

[window.cpp, строка 351](../source/scene/98ae49b43f623c.html#f11)

Возвращает значение свойства `initial_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-afcbafb5dda27e"></a>

### `set_current_screen(index: int) → void`

[window.cpp, строка 356](../source/scene/98ae49b43f623c.html#f12)

Записывает значение свойства `current_screen`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16ef3b8ed0ba9e"></a>

### `get_current_screen() → int`

[window.cpp, строка 366](../source/scene/98ae49b43f623c.html#f13)

Возвращает значение свойства `current_screen`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cc861d9fd26099"></a>

### `set_position(position: Vector2i) → void`

[window.cpp, строка 375](../source/scene/98ae49b43f623c.html#f14)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-db428f33488db4"></a>

### `get_position() → Vector2i`

[window.cpp, строка 388](../source/scene/98ae49b43f623c.html#f15)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-711be3c344d5c7"></a>

### `set_size(size: Vector2i) → void`

[window.cpp, строка 413](../source/scene/98ae49b43f623c.html#f17)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-99ef2bd0fa3bb0"></a>

### `get_size() → Vector2i`

[window.cpp, строка 427](../source/scene/98ae49b43f623c.html#f18)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3234192ebc2e4e"></a>

### `set_max_size(max_size: Vector2i) → void`

[window.cpp, строка 489](../source/scene/98ae49b43f623c.html#f24)

Записывает значение свойства `max_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d19684e9587a5"></a>

### `get_max_size() → Vector2i`

[window.cpp, строка 507](../source/scene/98ae49b43f623c.html#f25)

Возвращает значение свойства `max_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1a2d537f612b35"></a>

### `set_min_size(min_size: Vector2i) → void`

[window.cpp, строка 512](../source/scene/98ae49b43f623c.html#f26)

Записывает значение свойства `min_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-19a30c20055f84"></a>

### `get_min_size() → Vector2i`

[window.cpp, строка 530](../source/scene/98ae49b43f623c.html#f27)

Возвращает значение свойства `min_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d30bc0537ffadb"></a>

### `set_mode(mode: enum::Window.Mode) → void`

[window.cpp, строка 535](../source/scene/98ae49b43f623c.html#f28)

Записывает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f6343ea3fcc33"></a>

### `get_mode() → enum::Window.Mode`

[window.cpp, строка 547](../source/scene/98ae49b43f623c.html#f29)

Возвращает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-59c828dc2abc7d"></a>

### `set_hdr_output_requested(requested: bool) → void`

[window.cpp, строка 588](../source/scene/98ae49b43f623c.html#f33)

Записывает значение свойства `hdr_output_requested`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c1e27d7b5eee87"></a>

### `is_hdr_output_requested() → bool`

[window.cpp, строка 600](../source/scene/98ae49b43f623c.html#f34)

Возвращает значение свойства `hdr_output_requested`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5982e8e3c6cfd"></a>

### `set_visible(visible: bool) → void`

[window.cpp, строка 1006](../source/scene/98ae49b43f623c.html#f59)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-925fb636226aab"></a>

### `is_visible() → bool`

[window.cpp, строка 1236](../source/scene/98ae49b43f623c.html#f69)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f17182ef7847e"></a>

### `set_transient(transient: bool) → void`

[window.cpp, строка 1171](../source/scene/98ae49b43f623c.html#f63)

Записывает значение свойства `transient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a37252e56c8c3"></a>

### `is_transient() → bool`

[window.cpp, строка 1192](../source/scene/98ae49b43f623c.html#f64)

Возвращает значение свойства `transient`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-51dbbab3dbe0ea"></a>

### `set_transient_to_focused(enable: bool) → void`

[window.cpp, строка 1196](../source/scene/98ae49b43f623c.html#f65)

Записывает значение свойства `transient_to_focused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad9f1c3a0d88f1"></a>

### `is_transient_to_focused() → bool`

[window.cpp, строка 1205](../source/scene/98ae49b43f623c.html#f66)

Возвращает значение свойства `transient_to_focused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d04dd2e3d69701"></a>

### `set_exclusive(exclusive: bool) → void`

[window.cpp, строка 1210](../source/scene/98ae49b43f623c.html#f67)

Записывает значение свойства `exclusive`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55e5a51d618cdb"></a>

### `is_exclusive() → bool`

[window.cpp, строка 1231](../source/scene/98ae49b43f623c.html#f68)

Возвращает значение свойства `exclusive`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8e634ea103546"></a>

### `set_force_native(force_native: bool) → void`

[window.cpp, строка 1457](../source/scene/98ae49b43f623c.html#f74)

Записывает значение свойства `force_native`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f594052f817e49"></a>

### `get_force_native() → bool`

[window.cpp, строка 1473](../source/scene/98ae49b43f623c.html#f75)

Возвращает значение свойства `force_native`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1dce2e31f6d264"></a>

### `set_content_scale_size(size: Vector2i) → void`

[window.cpp, строка 1829](../source/scene/98ae49b43f623c.html#f83)

Записывает значение свойства `content_scale_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a92ae028f6bab0"></a>

### `get_content_scale_size() → Vector2i`

[window.cpp, строка 1837](../source/scene/98ae49b43f623c.html#f84)

Возвращает значение свойства `content_scale_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-725bf5af722d4d"></a>

### `set_content_scale_mode(mode: enum::Window.ContentScaleMode) → void`

[window.cpp, строка 1842](../source/scene/98ae49b43f623c.html#f85)

Записывает значение свойства `content_scale_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e38e9e4111fdba"></a>

### `get_content_scale_mode() → enum::Window.ContentScaleMode`

[window.cpp, строка 1848](../source/scene/98ae49b43f623c.html#f86)

Возвращает значение свойства `content_scale_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1bdfd9c2075df5"></a>

### `set_content_scale_aspect(aspect: enum::Window.ContentScaleAspect) → void`

[window.cpp, строка 1853](../source/scene/98ae49b43f623c.html#f87)

Записывает значение свойства `content_scale_aspect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-87c76086711ac6"></a>

### `get_content_scale_aspect() → enum::Window.ContentScaleAspect`

[window.cpp, строка 1859](../source/scene/98ae49b43f623c.html#f88)

Возвращает значение свойства `content_scale_aspect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4458057c57039a"></a>

### `set_content_scale_stretch(stretch: enum::Window.ContentScaleStretch) → void`

[window.cpp, строка 1864](../source/scene/98ae49b43f623c.html#f89)

Записывает значение свойства `content_scale_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aadea4dd0363bc"></a>

### `get_content_scale_stretch() → enum::Window.ContentScaleStretch`

[window.cpp, строка 1869](../source/scene/98ae49b43f623c.html#f90)

Возвращает значение свойства `content_scale_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8e462158699648"></a>

### `set_nonclient_area(area: Rect2i) → void`

[window.cpp, строка 1899](../source/scene/98ae49b43f623c.html#f95)

Записывает значение свойства `nonclient_area`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dbfb204adc26a9"></a>

### `get_nonclient_area() → Rect2i`

[window.cpp, строка 1904](../source/scene/98ae49b43f623c.html#f96)

Возвращает значение свойства `nonclient_area`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33c8616bc06137"></a>

### `set_keep_title_visible(title_visible: bool) → void`

[window.cpp, строка 1873](../source/scene/98ae49b43f623c.html#f91)

Записывает значение свойства `keep_title_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-009e422c796078"></a>

### `get_keep_title_visible() → bool`

[window.cpp, строка 1883](../source/scene/98ae49b43f623c.html#f92)

Возвращает значение свойства `keep_title_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-54add80ea8eb31"></a>

### `set_content_scale_factor(factor: float) → void`

[window.cpp, строка 1887](../source/scene/98ae49b43f623c.html#f93)

Записывает значение свойства `content_scale_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bfc84238619fd4"></a>

### `get_content_scale_factor() → float`

[window.cpp, строка 1894](../source/scene/98ae49b43f623c.html#f94)

Возвращает значение свойства `content_scale_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5dc6da65483054"></a>

### `set_mouse_passthrough_polygon(polygon: PackedVector2Array) → void`

[window.cpp, строка 1921](../source/scene/98ae49b43f623c.html#f98)

Записывает значение свойства `mouse_passthrough_polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3ff816ec41735"></a>

### `get_mouse_passthrough_polygon() → PackedVector2Array`

[window.cpp, строка 1930](../source/scene/98ae49b43f623c.html#f99)

Возвращает значение свойства `mouse_passthrough_polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cd43ab020818b0"></a>

### `set_wrap_controls(enable: bool) → void`

[window.cpp, строка 1934](../source/scene/98ae49b43f623c.html#f100)

Записывает значение свойства `wrap_controls`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d939437ab089"></a>

### `is_wrapping_controls() → bool`

[window.cpp, строка 1949](../source/scene/98ae49b43f623c.html#f101)

Возвращает значение свойства `wrap_controls`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9377c4e3df47c"></a>

### `set_theme(theme: Theme) → void`

[window.cpp, строка 2532](../source/scene/98ae49b43f623c.html#f145)

Записывает значение свойства `theme`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c49f18d0ae2b6b"></a>

### `get_theme() → Theme`

[window.cpp, строка 2564](../source/scene/98ae49b43f623c.html#f146)

Возвращает значение свойства `theme`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c125f24390c70b"></a>

### `set_theme_type_variation(theme_type: StringName) → void`

[window.cpp, строка 2615](../source/scene/98ae49b43f623c.html#f152)

Записывает значение свойства `theme_type_variation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-64a4d214defcd3"></a>

### `get_theme_type_variation() → StringName`

[window.cpp, строка 2623](../source/scene/98ae49b43f623c.html#f153)

Возвращает значение свойства `theme_type_variation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50f37f801bc3f8"></a>

### `set_accessibility_name(name: String) → void`

[window.cpp, строка 2467](../source/scene/98ae49b43f623c.html#f134)

Записывает значение свойства `accessibility_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ebab12e045ef28"></a>

### `get_accessibility_name() → String`

[window.cpp, строка 2476](../source/scene/98ae49b43f623c.html#f135)

Возвращает значение свойства `accessibility_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b00bcebeefb53e"></a>

### `set_accessibility_description(description: String) → void`

[window.cpp, строка 2480](../source/scene/98ae49b43f623c.html#f136)

Записывает значение свойства `accessibility_description`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ab6fda563d2d6"></a>

### `get_accessibility_description() → String`

[window.cpp, строка 2488](../source/scene/98ae49b43f623c.html#f137)

Возвращает значение свойства `accessibility_description`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc273765b5bdfd"></a>

### `set_auto_translate(enable: bool) → void`

[window.cpp, строка 3222](../source/scene/98ae49b43f623c.html#f200)

Записывает значение свойства `auto_translate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ace949ce8658b"></a>

### `is_auto_translating() → bool`

[window.cpp, строка 3227](../source/scene/98ae49b43f623c.html#f201)

Возвращает значение свойства `auto_translate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/window.cpp](../source/scene/98ae49b43f623c.html)
- [scene/main/window.h](../source/scene/1205bb29396700.html)
