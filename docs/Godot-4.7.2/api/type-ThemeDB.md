# ThemeDB

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ThemeDB.xml)

Синглтон, предоставляющий доступ к статической информации о ресурсах [Theme](type-Theme.md), используемых движком и вашим проектом.

Этот синглтон обеспечивает доступ к статической информации о ресурсах [Theme](type-Theme.md), используемых движком и вашими проектами. Вы можете получить тему движка по умолчанию, а также настроенную тему вашего проекта.
[ThemeDB](type-ThemeDB.md) также содержит резервные значения для свойств темы.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-24419c97a45bc5"></a>

### `get_default_theme() → Theme`

[theme_db.cpp, строка 124](../source/scene/7393279d389b07.html#f4)

Возвращает ссылку на [Theme](type-Theme.md) по умолчанию движка . Этот ресурс темы отвечает за внешний вид узлов [Control](type-Control.md) «из коробки» и не может быть переопределен.

<a id="entry-de1eddcd528e78"></a>

### `get_project_theme() → Theme`

[theme_db.cpp, строка 132](../source/scene/7393279d389b07.html#f6)

Возвращает ссылку на пользовательский [Theme](type-Theme.md) проекта. Эти ресурсы темы позволяют переопределить тему движка по умолчанию для каждого узла управления в проекте.
Чтобы задать тему проекта, см. `ProjectSettings.gui/theme/custom`.

## Свойства

<a id="entry-c51eb2ecf18178"></a>

### `fallback_base_scale`

Тип `float` · Запись `set_fallback_base_scale` · Чтение `get_fallback_base_scale` · По умолчанию `1.0`

Резервный базовый масштабный коэффициент каждого узла [Control](type-Control.md) и ресурса [Theme](type-Theme.md). Используется, когда для элемента управления недоступно другое значение.
См. также `Theme.default_base_scale`.

<a id="entry-0bdfaf1cf9ef35"></a>

### `fallback_font`

Тип `Font` · Запись `set_fallback_font` · Чтение `get_fallback_font`

Резервный шрифт каждого узла [Control](type-Control.md) и ресурса [Theme](type-Theme.md). Используется, когда для элемента управления недоступно другое значение.
См. также `Theme.default_font`.

<a id="entry-839c3723872707"></a>

### `fallback_font_size`

Тип `int` · Запись `set_fallback_font_size` · Чтение `get_fallback_font_size` · По умолчанию `16`

Резервный размер шрифта каждого узла [Control](type-Control.md) и ресурса [Theme](type-Theme.md). Используется, когда для элемента управления недоступно другое значение.
См. также `Theme.default_font_size`.

<a id="entry-e5237fbab9ada2"></a>

### `fallback_icon`

Тип `Texture2D` · Запись `set_fallback_icon` · Чтение `get_fallback_icon`

Значок (иконка) резервного копирования каждого узла [Control](type-Control.md) и ресурса [Theme](type-Theme.md). Используется, когда для элемента управления недоступно другое значение.

<a id="entry-dec735171cb7d9"></a>

### `fallback_stylebox`

Тип `StyleBox` · Запись `set_fallback_stylebox` · Чтение `get_fallback_stylebox`

Резервный stylebox каждого узла [Control](type-Control.md) и ресурса [Theme](type-Theme.md). Используется, когда для элемента управления недоступно другое значение.

## Сигналы

<a id="entry-048bc9f963f0f9"></a>

### `fallback_changed()`

Выдается, когда одно из резервных значений было изменено. Используйте его для обновления внешнего вида элементов управления, которые могут полагаться на резервные элементы темы.

## Дополнительные методы в дампе Windows

<a id="entry-e7ad88426ad311"></a>

### `set_fallback_base_scale(base_scale: float) → void`

[theme_db.cpp, строка 138](../source/scene/7393279d389b07.html#f7)

Записывает значение свойства `fallback_base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c50483bd68c3e7"></a>

### `get_fallback_base_scale() → float`

[theme_db.cpp, строка 147](../source/scene/7393279d389b07.html#f8)

Возвращает значение свойства `fallback_base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-288e6037b28168"></a>

### `set_fallback_font(font: Font) → void`

[theme_db.cpp, строка 151](../source/scene/7393279d389b07.html#f9)

Записывает значение свойства `fallback_font`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2cb6b2a76370df"></a>

### `get_fallback_font() → Font`

[theme_db.cpp, строка 160](../source/scene/7393279d389b07.html#f10)

Возвращает значение свойства `fallback_font`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8b82d14e5a476a"></a>

### `set_fallback_font_size(font_size: int) → void`

[theme_db.cpp, строка 164](../source/scene/7393279d389b07.html#f11)

Записывает значение свойства `fallback_font_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-41af1bb24a294c"></a>

### `get_fallback_font_size() → int`

[theme_db.cpp, строка 173](../source/scene/7393279d389b07.html#f12)

Возвращает значение свойства `fallback_font_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-150a9bdb5eecaf"></a>

### `set_fallback_icon(icon: Texture2D) → void`

[theme_db.cpp, строка 177](../source/scene/7393279d389b07.html#f13)

Записывает значение свойства `fallback_icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7901b595f2b73f"></a>

### `get_fallback_icon() → Texture2D`

[theme_db.cpp, строка 186](../source/scene/7393279d389b07.html#f14)

Возвращает значение свойства `fallback_icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e74508f0b89f64"></a>

### `set_fallback_stylebox(stylebox: StyleBox) → void`

[theme_db.cpp, строка 190](../source/scene/7393279d389b07.html#f15)

Записывает значение свойства `fallback_stylebox`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e6fbdecdbd2e41"></a>

### `get_fallback_stylebox() → StyleBox`

[theme_db.cpp, строка 199](../source/scene/7393279d389b07.html#f16)

Возвращает значение свойства `fallback_stylebox`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/theme/theme_db.cpp](../source/scene/7393279d389b07.html)
