# Theme

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Theme.xml)

Ресурс, используемый для стилизации/скининга оформления [Control](type-Control.md) и [Window](type-Window.md).

Ресурс, используемый для стилизации/стиля узлов [Control](type-Control.md) и [Window](type-Window.md). В то время как отдельные элементы управления могут быть стилизованы с использованием их локальных переопределений темы (см. `Control.add_theme_color_override`), ресурсы темы позволяют вам хранить и применять одни и те же настройки ко всем элементам управления, разделяющим один и тот же тип (например, стилизовать все [Button](type-Button.md) одинаково). Один ресурс темы можно использовать для всего проекта, но вы также можете установить отдельный ресурс темы для ветви узлов управления. Ресурс темы, назначенный элементу управления, применяется к самому элементу управления, а также ко всем его прямым и косвенным дочерним элементам (при условии, что цепочка элементов управления не прерывается).
Используйте `ProjectSettings.gui/theme/custom`, чтобы настроить тему области проекта, которая будет доступна для каждого элемента управления в вашем проекте.
Используйте `Control.theme` любого узла управления, чтобы настроить тему, которая будет доступна для этого элемента управления и всех его прямых и косвенных дочерних элементов.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [GUI skinning](../manual/tutorials/ui/gui_skinning.html)
- [Using the theme editor](../manual/tutorials/ui/gui_using_theme_editor.html)

## Методы

<a id="entry-51947204f59382"></a>

### `add_type(theme_type: StringName) → void`

[theme.cpp, строка 1297](../source/scene/1e70ba716d76d9.html#f99)

Добавляет пустой тип темы для каждого допустимого типа данных.
**Примечание:** Пустые типы не сохраняются с темой. Этот метод существует только для выполнения изменений в памяти ресурса. Используйте доступные методы `set_*` для добавления элементов темы.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[theme.cpp, строка 1781](../source/scene/1e70ba716d76d9.html#f124)

Удаляет все свойства темы, определенные в ресурсе темы.

<a id="entry-2dd9fca73c9273"></a>

### `clear_color(name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 792](../source/scene/1e70ba716d76d9.html#f66)

Удаляет свойство [Color](type-Color.md), определенное `name` и `theme_type`, если оно существует.
Не выполняется, если оно не существует. Используйте `has_color` для проверки существования.

<a id="entry-3ae8fe3caf10fd"></a>

### `clear_constant(name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 889](../source/scene/1e70ba716d76d9.html#f77)

Удаляет константное свойство, определенное `name` и `theme_type`, если оно существует.
Не выполняется, если оно не существует. Используйте `has_constant` для проверки существования.

<a id="entry-31965201550923"></a>

### `clear_font(name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 577](../source/scene/1e70ba716d76d9.html#f43)

Удаляет свойство [Font](type-Font.md), определенное `name` и `theme_type`, если оно существует.
Не выполняется, если оно не существует. Используйте `has_font` для проверки существования.

<a id="entry-384b1ef80cafe4"></a>

### `clear_font_size(name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 695](../source/scene/1e70ba716d76d9.html#f55)

Удаляет свойство размера шрифта, определенное `name` и `theme_type`, если оно существует.
Не выполняется, если оно не существует. Используйте `has_font_size` для проверки существования.

<a id="entry-297e8163364396"></a>

### `clear_icon(name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 329](../source/scene/1e70ba716d76d9.html#f20)

Удаляет свойство значка, определенное `name` и `theme_type`, если оно существует.
Не выполняется, если оно не существует. Используйте `has_icon` для проверки существования.

<a id="entry-f97d92eda35327"></a>

### `clear_stylebox(name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 450](../source/scene/1e70ba716d76d9.html#f31)

Удаляет свойство [StyleBox](type-StyleBox.md), определенное `name` и `theme_type`, если оно существует.
Не выполняется, если оно не существует. Используйте `has_stylebox` для проверки существования.

<a id="entry-e96d01c16ef144"></a>

### `clear_theme_item(data_type: int, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 1086](../source/scene/1e70ba716d76d9.html#f88)

Аргумент `data_type` · Перечисление `Theme.DataType`

Удаляет свойство темы `data_type`, определенное `name` и `theme_type`, если оно существует.
Не выполняется, если оно не существует. Используйте `has_theme_item` для проверки существования.
**Примечание:** Этот метод аналогичен вызову соответствующего метода, специфичного для типа данных, но может использоваться для более общей логики.

<a id="entry-77ea29c4b1dcdf"></a>

### `clear_type_variation(theme_type: StringName) → void`

[theme.cpp, строка 1259](../source/scene/1e70ba716d76d9.html#f96)

Снимает отметку `theme_type` как вариации другого типа темы. См. `set_type_variation`.

<a id="entry-b5f0a3c28b471a"></a>

### `get_color(name: StringName, theme_type: StringName) → Color`

[theme.cpp, строка 763](../source/scene/1e70ba716d76d9.html#f62)

Модификаторы `const`

Возвращает свойство [Color](type-Color.md), определенное `name` и `theme_type`, если оно существует.
Возвращает значение цвета по умолчанию, если свойство не существует. Используйте `has_color` для проверки существования.

<a id="entry-821b19576655fa"></a>

### `get_color_list(theme_type: String) → PackedStringArray`

[theme.cpp, строка 801](../source/scene/1e70ba716d76d9.html#f67)

Модификаторы `const`

Возвращает список имен для свойств [Color](type-Color.md), определенных с помощью `theme_type`. Используйте `get_color_type_list`, чтобы получить список возможных имен типов темы.

<a id="entry-4ae0a1cb060bd0"></a>

### `get_color_type_list() → PackedStringArray`

[theme.cpp, строка 841](../source/scene/1e70ba716d76d9.html#f71)

Модификаторы `const`

Возвращает список всех уникальных названий типов тем для свойств [Color](type-Color.md). Используйте `get_type_list`, чтобы получить список всех уникальных типов тем.

<a id="entry-2f779ae47e2abe"></a>

### `get_constant(name: StringName, theme_type: StringName) → int`

[theme.cpp, строка 860](../source/scene/1e70ba716d76d9.html#f73)

Модификаторы `const`

Возвращает константное свойство, определенное `name` и `theme_type`, если оно существует.
Возвращает `0`, если свойство не существует. Используйте `has_constant` для проверки существования.

<a id="entry-3421b1796be62f"></a>

### `get_constant_list(theme_type: String) → PackedStringArray`

[theme.cpp, строка 898](../source/scene/1e70ba716d76d9.html#f78)

Модификаторы `const`

Возвращает список имен для константных свойств, определенных с помощью `theme_type`. Используйте `get_constant_type_list` для получения списка возможных имен типов тем.

<a id="entry-3883f1bbbb676e"></a>

### `get_constant_type_list() → PackedStringArray`

[theme.cpp, строка 938](../source/scene/1e70ba716d76d9.html#f82)

Модификаторы `const`

Возвращает список всех уникальных названий типов тем для константных свойств. Используйте `get_type_list`, чтобы получить список всех уникальных типов тем.

<a id="entry-f9494f7c9f4ba8"></a>

### `get_font(name: StringName, theme_type: StringName) → Font`

[theme.cpp, строка 542](../source/scene/1e70ba716d76d9.html#f38)

Модификаторы `const`

Возвращает свойство [Font](type-Font.md), определенное `name` и `theme_type`, если оно существует.
Возвращает шрифт темы по умолчанию, если свойство не существует и шрифт темы по умолчанию установлен (см. `default_font`). Используйте `has_font` для проверки существования свойства и `has_default_font` для проверки существования шрифта темы по умолчанию.
Возвращает значение резервного шрифта движка, если ни один из них не существует (см. `ThemeDB.fallback_font`).

<a id="entry-41dab4d735afaa"></a>

### `get_font_list(theme_type: String) → PackedStringArray`

[theme.cpp, строка 590](../source/scene/1e70ba716d76d9.html#f44)

Модификаторы `const`

Возвращает список имен для свойств [Font](type-Font.md), определенных с помощью `theme_type`. Используйте `get_font_type_list`, чтобы получить список возможных имен типов темы.

<a id="entry-dc3346c7acd3c3"></a>

### `get_font_size(name: StringName, theme_type: StringName) → int`

[theme.cpp, строка 660](../source/scene/1e70ba716d76d9.html#f50)

Модификаторы `const`

Возвращает свойство размера шрифта, определенное `name` и `theme_type`, если оно существует.
Возвращает размер шрифта темы по умолчанию, если свойство не существует и размер шрифта темы по умолчанию установлен (см. `default_font_size`). Используйте `has_font_size` для проверки существования свойства и `has_default_font_size` для проверки существования шрифта темы по умолчанию.
Возвращает значение резервного размера шрифта движка, если ни то, ни другое не существует (см. `ThemeDB.fallback_font_size`).

<a id="entry-96950fae3cf86f"></a>

### `get_font_size_list(theme_type: String) → PackedStringArray`

[theme.cpp, строка 704](../source/scene/1e70ba716d76d9.html#f56)

Модификаторы `const`

Возвращает список имен для свойств размера шрифта, определенных с помощью `theme_type`. Используйте `get_font_size_type_list`, чтобы получить список возможных имен типов темы.

<a id="entry-4368bb39a2a393"></a>

### `get_font_size_type_list() → PackedStringArray`

[theme.cpp, строка 744](../source/scene/1e70ba716d76d9.html#f60)

Модификаторы `const`

Возвращает список всех уникальных названий типов тем для свойств размера шрифта. Используйте `get_type_list`, чтобы получить список всех уникальных типов тем.

<a id="entry-750f62762abfd9"></a>

### `get_font_type_list() → PackedStringArray`

[theme.cpp, строка 641](../source/scene/1e70ba716d76d9.html#f48)

Модификаторы `const`

Возвращает список всех уникальных названий типов тем для свойств [Font](type-Font.md). Используйте `get_type_list`, чтобы получить список всех уникальных типов тем.

<a id="entry-d22676df2dd9d3"></a>

### `get_icon(name: StringName, theme_type: StringName) → Texture2D`

[theme.cpp, строка 300](../source/scene/1e70ba716d76d9.html#f16)

Модификаторы `const`

Возвращает свойство значка, определенное `name` и `theme_type`, если оно существует.
Возвращает значение значка резервного движка, если свойство не существует (см. `ThemeDB.fallback_icon`). Используйте `has_icon` для проверки существования.

<a id="entry-ad7a44d1a8ee3a"></a>

### `get_icon_list(theme_type: String) → PackedStringArray`

[theme.cpp, строка 342](../source/scene/1e70ba716d76d9.html#f21)

Модификаторы `const`

Возвращает список имен для свойств значка, определенных с помощью `theme_type`. Используйте `get_icon_type_list` для получения списка возможных имен типов темы.

<a id="entry-28d2bb718244a2"></a>

### `get_icon_type_list() → PackedStringArray`

[theme.cpp, строка 393](../source/scene/1e70ba716d76d9.html#f25)

Модификаторы `const`

Возвращает список всех уникальных названий типов тем для свойств значка. Используйте `get_type_list`, чтобы получить список всех уникальных типов тем.

<a id="entry-946ef19f394848"></a>

### `get_stylebox(name: StringName, theme_type: StringName) → StyleBox`

[theme.cpp, строка 421](../source/scene/1e70ba716d76d9.html#f27)

Модификаторы `const`

Возвращает свойство [StyleBox](type-StyleBox.md), определенное `name` и `theme_type`, если оно существует.
Возвращает резервное значение stylebox движка, если свойство не существует (см. `ThemeDB.fallback_stylebox`). Используйте `has_stylebox` для проверки существования.

<a id="entry-4179d111a971fa"></a>

### `get_stylebox_list(theme_type: String) → PackedStringArray`

[theme.cpp, строка 463](../source/scene/1e70ba716d76d9.html#f32)

Модификаторы `const`

Возвращает список имен для свойств [StyleBox](type-StyleBox.md), определенных с помощью `theme_type`. Используйте `get_stylebox_type_list`, чтобы получить список возможных имен типов тем.

<a id="entry-26177a9847a5e0"></a>

### `get_stylebox_type_list() → PackedStringArray`

[theme.cpp, строка 514](../source/scene/1e70ba716d76d9.html#f36)

Модификаторы `const`

Возвращает список всех уникальных названий типов тем для свойств [StyleBox](type-StyleBox.md). Используйте `get_type_list`, чтобы получить список всех уникальных типов тем.

<a id="entry-c572db0dac5dbb"></a>

### `get_theme_item(data_type: int, name: StringName, theme_type: StringName) → Variant`

[theme.cpp, строка 990](../source/scene/1e70ba716d76d9.html#f84)

Модификаторы `const`

Аргумент `data_type` · Перечисление `Theme.DataType`

Возвращает свойство темы `data_type`, определенное `name` и `theme_type`, если оно существует.
Возвращает резервное значение движка, если свойство не существует (см. [ThemeDB](type-ThemeDB.md)). Используйте `has_theme_item` для проверки существования.
**Примечание:** Этот метод аналогичен вызову соответствующего метода, специфичного для типа данных, но может использоваться для более обобщенной логики.

<a id="entry-8fd0e88bf5414d"></a>

### `get_theme_item_list(data_type: int, theme_type: String) → PackedStringArray`

[theme.cpp, строка 1111](../source/scene/1e70ba716d76d9.html#f89)

Модификаторы `const`

Аргумент `data_type` · Перечисление `Theme.DataType`

Возвращает список имен для свойств `data_type`, определенных с помощью `theme_type`. Используйте `get_theme_item_type_list`, чтобы получить список возможных имен типов темы.
**Примечание:** Этот метод аналогичен вызову соответствующего метода, специфичного для типа данных, но может использоваться для более обобщенной логики.

<a id="entry-53177926ed456c"></a>

### `get_theme_item_type_list(data_type: int) → PackedStringArray`

[theme.cpp, строка 1211](../source/scene/1e70ba716d76d9.html#f93)

Модификаторы `const`

Аргумент `data_type` · Перечисление `Theme.DataType`

Возвращает список всех уникальных названий типов тем для свойств `data_type`. Используйте `get_type_list`, чтобы получить список всех уникальных типов тем.
**Примечание:** Этот метод аналогичен вызову соответствующего метода, специфичного для типа данных, но может использоваться для более обобщенной логики.

<a id="entry-9885c1759fa0d9"></a>

### `get_type_list() → PackedStringArray`

[theme.cpp, строка 1358](../source/scene/1e70ba716d76d9.html#f102)

Модификаторы `const`

Возвращает список всех уникальных названий типов тем. Используйте соответствующий метод `get_*_type_list`, чтобы получить список уникальных типов тем для одного типа данных.

<a id="entry-e3c88aca8a2fb7"></a>

### `get_type_variation_base(theme_type: StringName) → StringName`

[theme.cpp, строка 1269](../source/scene/1e70ba716d76d9.html#f97)

Модификаторы `const`

Возвращает имя базового типа темы, если `theme_type` является допустимым типом вариации. В противном случае возвращает пустую строку.

<a id="entry-96126115bc7710"></a>

### `get_type_variation_list(base_type: StringName) → PackedStringArray`

[theme.cpp, строка 1277](../source/scene/1e70ba716d76d9.html#f98)

Модификаторы `const`

Возвращает список всех вариаций типов для заданного `base_type`.

<a id="entry-3a8affef4838c1"></a>

### `has_color(name: StringName, theme_type: StringName) → bool`

[theme.cpp, строка 771](../source/scene/1e70ba716d76d9.html#f63)

Модификаторы `const`

Возвращает `true`, если свойство [Color](type-Color.md), определенное `name` и `theme_type`, существует. 
Возвращает `false`, если оно не существует. Используйте `set_color`, чтобы определить его.

<a id="entry-896580dccc965e"></a>

### `has_constant(name: StringName, theme_type: StringName) → bool`

[theme.cpp, строка 868](../source/scene/1e70ba716d76d9.html#f74)

Модификаторы `const`

Возвращает `true`, если константное свойство, определенное `name` и `theme_type`, существует. 
Возвращает `false`, если оно не существует. Используйте `set_constant`, чтобы определить его.

<a id="entry-03e4c706365e22"></a>

### `has_default_base_scale() → bool`

[theme.cpp, строка 232](../source/scene/1e70ba716d76d9.html#f8)

Модификаторы `const`

Возвращает `true`, если `default_base_scale` имеет допустимое значение.
Возвращает `false`, если нет. Значение должно быть больше `0.0`, чтобы считаться допустимым.

<a id="entry-6350f70e62c9ef"></a>

### `has_default_font() → bool`

[theme.cpp, строка 258](../source/scene/1e70ba716d76d9.html#f11)

Модификаторы `const`

Возвращает `true`, если `default_font` имеет допустимое значение. 
Возвращает `false`, если нет.

<a id="entry-a17e38da421710"></a>

### `has_default_font_size() → bool`

[theme.cpp, строка 276](../source/scene/1e70ba716d76d9.html#f14)

Модификаторы `const`

Возвращает `true`, если `default_font_size` имеет допустимое значение.
Возвращает `false`, если нет. Значение должно быть больше `0`, чтобы считаться допустимым.

<a id="entry-0f3a845e99bc6c"></a>

### `has_font(name: StringName, theme_type: StringName) → bool`

[theme.cpp, строка 552](../source/scene/1e70ba716d76d9.html#f39)

Модификаторы `const`

Возвращает `true`, если свойство [Font](type-Font.md), определенное `name` и `theme_type`, существует, или если установлен шрифт темы по умолчанию (см. `has_default_font`).
Возвращает `false`, если ни то, ни другое не существует. Используйте `set_font` для определения свойства.

<a id="entry-53d4b5d7ce22ac"></a>

### `has_font_size(name: StringName, theme_type: StringName) → bool`

[theme.cpp, строка 670](../source/scene/1e70ba716d76d9.html#f51)

Модификаторы `const`

Возвращает `true`, если свойство размера шрифта, определенное `name` и `theme_type`, существует, или если установлен размер шрифта темы по умолчанию (см. `has_default_font_size`).
Возвращает `false`, если ни то, ни другое не существует. Используйте `set_font_size` для определения свойства.

<a id="entry-916571848c5aa5"></a>

### `has_icon(name: StringName, theme_type: StringName) → bool`

[theme.cpp, строка 308](../source/scene/1e70ba716d76d9.html#f17)

Модификаторы `const`

Возвращает `true`, если свойство значка, определенное `name` и `theme_type`, существует. 
Возвращает `false`, если оно не существует. Используйте `set_icon`, чтобы определить его.

<a id="entry-cf6418a2138392"></a>

### `has_stylebox(name: StringName, theme_type: StringName) → bool`

[theme.cpp, строка 429](../source/scene/1e70ba716d76d9.html#f28)

Модификаторы `const`

Возвращает `true`, если свойство [StyleBox](type-StyleBox.md), определенное `name` и `theme_type`, существует. 
Возвращает `false`, если оно не существует. Используйте `set_stylebox`, чтобы определить его.

<a id="entry-7594e91808c22e"></a>

### `has_theme_item(data_type: int, name: StringName, theme_type: StringName) → bool`

[theme.cpp, строка 1011](../source/scene/1e70ba716d76d9.html#f85)

Модификаторы `const`

Аргумент `data_type` · Перечисление `Theme.DataType`

Возвращает `true`, если свойство темы `data_type`, определенное `name` и `theme_type`, существует.
Возвращает `false`, если оно не существует. Используйте `set_theme_item`, чтобы определить его.
**Примечание:** Этот метод аналогичен вызову соответствующего метода, специфичного для типа данных, но может использоваться для более обобщенной логики.

<a id="entry-1fd8c1134c4f5b"></a>

### `is_type_variation(theme_type: StringName, base_type: StringName) → bool`

[theme.cpp, строка 1255](../source/scene/1e70ba716d76d9.html#f95)

Модификаторы `const`

Возвращает `true`, если `theme_type` отмечен как вариация `base_type`.

<a id="entry-997f3feb6eb757"></a>

### `merge_with(other: Theme) → void`

[theme.cpp, строка 1699](../source/scene/1e70ba716d76d9.html#f123)

Добавляет отсутствующие и переопределяет существующие определения значениями из ресурса темы `other`.
**Примечание:** Это изменяет текущую тему. Если вы хотите объединить две темы, не изменяя ни одну из них, создайте новую пустую тему и объедините в нее две другие одну за другой.

<a id="entry-6cf2ac7f34e185"></a>

### `remove_type(theme_type: StringName) → void`

[theme.cpp, строка 1307](../source/scene/1e70ba716d76d9.html#f100)

Удаляет тип темы, изящно отбрасывая определенные элементы темы. Если тип является вариацией, эта информация также стирается. Если тип является базой для вариаций типа, эти вариации теряют свою базу.

<a id="entry-81b754f2983346"></a>

### `rename_color(old_name: StringName, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 779](../source/scene/1e70ba716d76d9.html#f65)

Переименовывает свойство [Color](type-Color.md), определенное `old_name` и `theme_type`, в `name`, если оно существует.
Не удается, если оно не существует или если похожее свойство с новым именем уже существует. Используйте `has_color` для проверки существования и `clear_color` для удаления существующего свойства.

<a id="entry-f22e1ab92a9e8a"></a>

### `rename_constant(old_name: StringName, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 876](../source/scene/1e70ba716d76d9.html#f76)

Переименовывает константное свойство, определенное `old_name` и `theme_type`, в `name`, если оно существует.
Не удается, если оно не существует или если похожее свойство с новым именем уже существует. Используйте `has_constant` для проверки существования и `clear_constant` для удаления существующего свойства.

<a id="entry-490feafa9165e9"></a>

### `rename_font(old_name: StringName, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 564](../source/scene/1e70ba716d76d9.html#f42)

Переименовывает свойство [Font](type-Font.md), определенное `old_name` и `theme_type`, в `name`, если оно существует.
Не удается, если оно не существует или если похожее свойство с новым именем уже существует. Используйте `has_font` для проверки существования и `clear_font` для удаления существующего свойства.

<a id="entry-738fdc97280cc9"></a>

### `rename_font_size(old_name: StringName, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 682](../source/scene/1e70ba716d76d9.html#f54)

Переименовывает свойство размера шрифта, определенное `old_name` и `theme_type`, в `name`, если оно существует.
Не удается, если оно не существует или если похожее свойство с новым именем уже существует. Используйте `has_font_size` для проверки существования и `clear_font_size` для удаления существующего свойства.

<a id="entry-42ce2bd4c134dd"></a>

### `rename_icon(old_name: StringName, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 316](../source/scene/1e70ba716d76d9.html#f19)

Переименовывает свойство значка, определенное `old_name` и `theme_type`, в `name`, если оно существует.
Не удается, если оно не существует или если похожее свойство с новым именем уже существует. Используйте `has_icon` для проверки существования и `clear_icon` для удаления существующего свойства.

<a id="entry-643f2b184d2299"></a>

### `rename_stylebox(old_name: StringName, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 437](../source/scene/1e70ba716d76d9.html#f30)

Переименовывает свойство [StyleBox](type-StyleBox.md), определенное `old_name` и `theme_type`, в `name`, если оно существует.
Не удается, если оно не существует или если похожее свойство с новым именем уже существует. Используйте `has_stylebox` для проверки существования и `clear_stylebox` для удаления существующего свойства.

<a id="entry-4bed513fe8a2d4"></a>

### `rename_theme_item(data_type: int, old_name: StringName, name: StringName, theme_type: StringName) → void`

[theme.cpp, строка 1061](../source/scene/1e70ba716d76d9.html#f87)

Аргумент `data_type` · Перечисление `Theme.DataType`

Переименовывает свойство темы `data_type`, определенное `old_name` и `theme_type`, в `name`, если оно существует.
Неудача, если оно не существует или если похожее свойство с новым именем уже существует. Используйте `has_theme_item` для проверки существования и `clear_theme_item` для удаления существующего свойства.
**Примечание:** Этот метод аналогичен вызову соответствующего метода, специфичного для типа данных, но может использоваться для более общей логики.

<a id="entry-e647a2770e2e31"></a>

### `rename_type(old_theme_type: StringName, theme_type: StringName) → void`

[theme.cpp, строка 1329](../source/scene/1e70ba716d76d9.html#f101)

Переименовывает тип темы `old_theme_type` в `theme_type`, если старый тип существует, а новый — нет.
**Примечание:** Переименование типа темы в пустое имя или вариации в тип, связанный со встроенным классом, удаляет связи между вариациями типов таким образом, что это нельзя отменить, просто отменив переименование.

<a id="entry-26e71d94bbc777"></a>

### `set_color(name: StringName, theme_type: StringName, color: Color) → void`

[theme.cpp, строка 753](../source/scene/1e70ba716d76d9.html#f61)

Создает или изменяет значение свойства [Color](type-Color.md), определенного `name` и `theme_type`. Используйте `clear_color` для удаления свойства.

<a id="entry-4ca4b9800e54d3"></a>

### `set_constant(name: StringName, theme_type: StringName, constant: int) → void`

[theme.cpp, строка 850](../source/scene/1e70ba716d76d9.html#f72)

Создает или изменяет значение константного свойства, определенного `name` и `theme_type`. Используйте `clear_constant` для удаления свойства.

<a id="entry-232f5e564727e7"></a>

### `set_font(name: StringName, theme_type: StringName, font: Font) → void`

[theme.cpp, строка 523](../source/scene/1e70ba716d76d9.html#f37)

Создает или изменяет значение свойства [Font](type-Font.md), определенного `name` и `theme_type`. Используйте `clear_font` для удаления свойства.

<a id="entry-5e04c2d3c810a4"></a>

### `set_font_size(name: StringName, theme_type: StringName, font_size: int) → void`

[theme.cpp, строка 650](../source/scene/1e70ba716d76d9.html#f49)

Создает или изменяет значение свойства размера шрифта, определенного `name` и `theme_type`. Используйте `clear_font_size` для удаления свойства.

<a id="entry-45f96a04b03c5e"></a>

### `set_icon(name: StringName, theme_type: StringName, texture: Texture2D) → void`

[theme.cpp, строка 281](../source/scene/1e70ba716d76d9.html#f15)

Создает или изменяет значение свойства значка, определенного `name` и `theme_type`. Используйте `clear_icon` для удаления свойства.

<a id="entry-7bb96e651749c4"></a>

### `set_stylebox(name: StringName, theme_type: StringName, texture: StyleBox) → void`

[theme.cpp, строка 402](../source/scene/1e70ba716d76d9.html#f26)

Создает или изменяет значение свойства [StyleBox](type-StyleBox.md), определенного `name` и `theme_type`. Используйте `clear_stylebox` для удаления свойства.

<a id="entry-71a4c0b17d4b84"></a>

### `set_theme_item(data_type: int, name: StringName, theme_type: StringName, value: Variant) → void`

[theme.cpp, строка 947](../source/scene/1e70ba716d76d9.html#f83)

Аргумент `data_type` · Перечисление `Theme.DataType`

Создает или изменяет значение свойства темы `data_type`, определенного `name` и `theme_type`. Используйте `clear_theme_item`, чтобы удалить свойство.
Завершается сбоем, если тип `value` не принимается `data_type`.
**Примечание:** Этот метод аналогичен вызову соответствующего метода, специфичного для типа данных, но может использоваться для более обобщенной логики.

<a id="entry-82249efdb96c18"></a>

### `set_type_variation(theme_type: StringName, base_type: StringName) → void`

[theme.cpp, строка 1237](../source/scene/1e70ba716d76d9.html#f94)

Отмечает `theme_type` как вариант `base_type`.
Это добавляет `theme_type` как предлагаемый вариант для `Control.theme_type_variation` в [Control](type-Control.md), который принадлежит классу `base_type`.
Вариации также могут быть вложенными, т. е. `base_type` может быть другим вариантом. Если цепочка вариантов заканчивается `base_type`, соответствующим классу [Control](type-Control.md), вся цепочка будет предложена в качестве вариантов.
**Примечание:** Предложения отображаются только в том случае, если этот ресурс темы установлен в качестве темы проекта по умолчанию. См. `ProjectSettings.gui/theme/custom`.

## Свойства

<a id="entry-9d26eeac66fa95"></a>

### `default_base_scale`

Тип `float` · Запись `set_default_base_scale` · Чтение `get_default_base_scale` · По умолчанию `0.0`

Базовый масштабный коэффициент по умолчанию для этого ресурса темы. Используется некоторыми элементами управления для масштабирования их визуальных свойств на основе глобального масштабного коэффициента. Если это значение установлено на `0.0`, используется глобальный масштабный коэффициент (см. `ThemeDB.fallback_base_scale`).
Используйте `has_default_base_scale`, чтобы проверить, является ли это значение допустимым.

<a id="entry-fd74f032061645"></a>

### `default_font`

Тип `Font` · Запись `set_default_font` · Чтение `get_default_font`

Шрифт по умолчанию этого ресурса темы. Используется как значение по умолчанию при попытке получить ресурс шрифта, который не существует в этой теме или находится в недопустимом состоянии. Если шрифт по умолчанию также отсутствует или недопустим, используется резервное значение движка (см. `ThemeDB.fallback_font`).
Используйте `has_default_font`, чтобы проверить, является ли это значение допустимым.

<a id="entry-8e1c4b6b56ecf8"></a>

### `default_font_size`

Тип `int` · Запись `set_default_font_size` · Чтение `get_default_font_size` · По умолчанию `-1`

Размер шрифта по умолчанию для этого ресурса темы. Используется как значение по умолчанию при попытке получить значение размера шрифта, которого нет в этой теме или которое находится в недопустимом состоянии. Если размер шрифта по умолчанию также отсутствует или недопустим, используется резервное значение движка (см. `ThemeDB.fallback_font_size`).
Значения ниже `1` недействительны и могут использоваться для сброса свойства. Используйте `has_default_font_size`, чтобы проверить, является ли это значение допустимым.

## Константы и перечисления

<a id="entry-3c829e3a84ec02"></a>

### `DATA_TYPE_COLOR`

Значение `0` · Перечисление `DataType`

Тип элемента темы [Color](type-Color.md).

<a id="entry-c7ee5041341045"></a>

### `DATA_TYPE_CONSTANT`

Значение `1` · Перечисление `DataType`

Константный тип элемента темы.

<a id="entry-98ca894a1a160c"></a>

### `DATA_TYPE_FONT`

Значение `2` · Перечисление `DataType`

Тип элемента темы [Font](type-Font.md).

<a id="entry-2491e2c0821376"></a>

### `DATA_TYPE_FONT_SIZE`

Значение `3` · Перечисление `DataType`

Тип элемента размера шрифта темы.

<a id="entry-851516e9cf6703"></a>

### `DATA_TYPE_ICON`

Значение `4` · Перечисление `DataType`

Значок темы [Texture2D](type-Texture2D.md) тип элемента.

<a id="entry-74e3347e61bf69"></a>

### `DATA_TYPE_STYLEBOX`

Значение `5` · Перечисление `DataType`

Тип элемента темы [StyleBox](type-StyleBox.md).

<a id="entry-11963e55192ffc"></a>

### `DATA_TYPE_MAX`

Значение `6` · Перечисление `DataType`

Максимальное значение для перечисления DataType.

## Дополнительные методы в дампе Windows

<a id="entry-b20a20b5539887"></a>

### `set_default_base_scale(base_scale: float) → void`

[theme.cpp, строка 218](../source/scene/1e70ba716d76d9.html#f6)

Записывает значение свойства `default_base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f1a3cb28ab3b5b"></a>

### `get_default_base_scale() → float`

[theme.cpp, строка 228](../source/scene/1e70ba716d76d9.html#f7)

Возвращает значение свойства `default_base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cff01c38d45939"></a>

### `set_default_font(font: Font) → void`

[theme.cpp, строка 236](../source/scene/1e70ba716d76d9.html#f9)

Записывает значение свойства `default_font`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-856f29c7b64c4a"></a>

### `get_default_font() → Font`

[theme.cpp, строка 254](../source/scene/1e70ba716d76d9.html#f10)

Возвращает значение свойства `default_font`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-18cb1f2d74fe4e"></a>

### `set_default_font_size(font_size: int) → void`

[theme.cpp, строка 262](../source/scene/1e70ba716d76d9.html#f12)

Записывает значение свойства `default_font_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ffbaa7664f53c8"></a>

### `get_default_font_size() → int`

[theme.cpp, строка 272](../source/scene/1e70ba716d76d9.html#f13)

Возвращает значение свойства `default_font_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/theme.cpp](../source/scene/1e70ba716d76d9.html)
