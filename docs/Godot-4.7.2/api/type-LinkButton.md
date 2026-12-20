# LinkButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LinkButton.xml)

Кнопка, представляющая ссылку.

Кнопка, представляющая ссылку. Этот тип кнопки в основном используется для взаимодействий, вызывающих изменение контекста (например, ссылка на веб-страницу).
См. также [BaseButton](type-BaseButton.md), который содержит общие свойства и методы, связанные с этим узлом.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-3f3dc589fc0d1f"></a>

### `ellipsis_char`

Тип `String` · Запись `set_ellipsis_char` · Чтение `get_ellipsis_char` · По умолчанию `"…"`

Символ многоточия, используемый для обрезки текста.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `3`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для LinkButton.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

<a id="entry-930044eb81a4b0"></a>

### `mouse_default_cursor_shape`

Тип `int` · Запись `set_default_cursor_shape` · Чтение `get_default_cursor_shape` · Переопределяет `Control` · Перечисление `Control.CursorShape` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для LinkButton.

Форма курсора по умолчанию для этого элемента управления. Полезно для плагинов Godot и приложений или игр, которые используют системные курсоры мыши.
**Примечание:** В Linux формы могут различаться в зависимости от темы курсора системы.

<a id="entry-7e0bd36a6849d9"></a>

### `structured_text_bidi_override`

Тип `int` · Запись `set_structured_text_bidi_override` · Чтение `get_structured_text_bidi_override` · Перечисление `TextServer.StructuredTextParser` · По умолчанию `0`

Установите переопределение алгоритма BiDi для структурированного текста.

<a id="entry-01c76e8b24592c"></a>

### `structured_text_bidi_override_options`

Тип `Array` · Запись `set_structured_text_bidi_override_options` · Чтение `get_structured_text_bidi_override_options` · По умолчанию `[]`

Установите дополнительные параметры для переопределения BiDi.

<a id="entry-567ed06344a635"></a>

### `text`

Тип `String` · Запись `set_text` · Чтение `get_text` · По умолчанию `""`

Текст кнопки, который будет отображаться внутри области кнопки.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `Control.TextDirection` · По умолчанию `0`

Направление написания базового текста.

<a id="entry-1bfe8fae2e73cd"></a>

### `text_overrun_behavior`

Тип `int` · Запись `set_text_overrun_behavior` · Чтение `get_text_overrun_behavior` · Перечисление `TextServer.OverrunBehavior` · По умолчанию `0`

Устанавливает поведение обрезки, когда текст выходит за пределы ограничивающего прямоугольника узла.

<a id="entry-90db9f1fe61e82"></a>

### `underline`

Тип `int` · Запись `set_underline_mode` · Чтение `get_underline_mode` · Перечисление `LinkButton.UnderlineMode` · По умолчанию `0`

Режим подчеркивания текста.

<a id="entry-97000d2854217d"></a>

### `uri`

Тип `String` · Запись `set_uri` · Чтение `get_uri` · По умолчанию `""`

[URI](https://en.wikipedia.org/wiki/Uniform_Resource_Identifier) для этой [LinkButton](type-LinkButton.md). Если задан допустимый URI, нажатие кнопки открывает URI с использованием программы операционной системы по умолчанию для протокола (через `OS.shell_open`). URL-адреса HTTP и HTTPS открывают веб-браузер по умолчанию.



```gdscript
uri = "https://godotengine.org"  # Открывает URL-адрес в веб-браузере по умолчанию.
uri = "C:\SomeFolder"  # Открывает проводник по указанному пути.
uri = "C:\SomeImage.png"  # Открывает указанное изображение в приложении для просмотра по умолчанию.
```




```csharp
Uri = "https://godotengine.org"; // Открывает URL-адрес в веб-браузере по умолчанию.
Uri = "C:\SomeFolder"; // Открывает проводник по указанному пути.
Uri = "C:\SomeImage.png"; // Открывает указанное изображение в приложении для просмотра по умолчанию.
```

## Элементы темы

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

[Color](type-Color.md) Текст по умолчанию для [LinkButton](type-LinkButton.md).

<a id="entry-376ca23ecf43dc"></a>

### `font_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

[Color ]Текст , используемый, когда [LinkButton](type-LinkButton.md) отключен.

<a id="entry-14d0198a2a2b73"></a>

### `font_focus_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

[Color](type-Color.md) текста , используемый, когда [LinkButton](type-LinkButton.md) находится в фокусе. Заменяет только обычный цвет текста кнопки. Отключенные, наведенные и нажатые состояния имеют приоритет над этим цветом.

<a id="entry-a59f2d3a0f8fa1"></a>

### `font_hover_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

[Color](type-Color.md) текста , используемый при наведении курсора на [LinkButton](type-LinkButton.md).

<a id="entry-fb349ae6a9c799"></a>

### `font_hover_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

[Color](type-Color.md) текста, используемый при наведении и нажатии на [LinkButton](type-LinkButton.md).

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста [LinkButton](type-LinkButton.md).

<a id="entry-feb8954be3ab94"></a>

### `font_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при нажатии [LinkButton](type-LinkButton.md).

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-578bd9b6aac808"></a>

### `underline_spacing`

Категория темы `constant` · Тип `int` · По умолчанию `2`

Вертикальное пространство между базовой линией текста и подчеркиванием.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md) текста [LinkButton](type-LinkButton.md).

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста [LinkButton](type-LinkButton.md).

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда [LinkButton](type-LinkButton.md) находится в фокусе. [Theme_item focus] [StyleBox](type-StyleBox.md) отображается *над* базовым [StyleBox](type-StyleBox.md), поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы базовый [StyleBox](type-StyleBox.md) оставался видимым. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

## Константы и перечисления

<a id="entry-f471e999aeb79d"></a>

### `UNDERLINE_MODE_ALWAYS`

Значение `0` · Перечисление `UnderlineMode`

В нижней части текста LinkButton всегда будет отображаться подчеркивание.

<a id="entry-8e52de18299b52"></a>

### `UNDERLINE_MODE_ON_HOVER`

Значение `1` · Перечисление `UnderlineMode`

При наведении курсора мыши на кнопку LinkButton в нижней части текста отображается подчеркивание.

<a id="entry-44aee416541b58"></a>

### `UNDERLINE_MODE_NEVER`

Значение `2` · Перечисление `UnderlineMode`

LinkButton никогда не будет отображать подчеркивание в нижней части текста.

## Дополнительные методы в дампе Windows

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[link_button.cpp, строка 58](../source/scene/5fb2fc59da3a47.html#f1)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[link_button.cpp, строка 70](../source/scene/5fb2fc59da3a47.html#f2)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-580b2ea613181d"></a>

### `set_text_overrun_behavior(overrun_behavior: enum::TextServer.OverrunBehavior) → void`

[link_button.cpp, строка 74](../source/scene/5fb2fc59da3a47.html#f3)

Записывает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4967d8c85ff72b"></a>

### `get_text_overrun_behavior() → enum::TextServer.OverrunBehavior`

[link_button.cpp, строка 83](../source/scene/5fb2fc59da3a47.html#f4)

Возвращает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20f673b698b786"></a>

### `set_ellipsis_char(char: String) → void`

[link_button.cpp, строка 95](../source/scene/5fb2fc59da3a47.html#f6)

Записывает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0e8990a885603"></a>

### `get_ellipsis_char() → String`

[link_button.cpp, строка 114](../source/scene/5fb2fc59da3a47.html#f7)

Возвращает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4055960d08f162"></a>

### `set_text_direction(direction: enum::Control.TextDirection) → void`

[link_button.cpp, строка 132](../source/scene/5fb2fc59da3a47.html#f11)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1916ae04c67d1e"></a>

### `get_text_direction() → enum::Control.TextDirection`

[link_button.cpp, строка 141](../source/scene/5fb2fc59da3a47.html#f12)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[link_button.cpp, строка 145](../source/scene/5fb2fc59da3a47.html#f13)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[link_button.cpp, строка 153](../source/scene/5fb2fc59da3a47.html#f14)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa6ed157a45bc4"></a>

### `set_uri(uri: String) → void`

[link_button.cpp, строка 157](../source/scene/5fb2fc59da3a47.html#f15)

Записывает значение свойства `uri`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1aff72c729c420"></a>

### `get_uri() → String`

[link_button.cpp, строка 164](../source/scene/5fb2fc59da3a47.html#f16)

Возвращает значение свойства `uri`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2b8a73cc07c0df"></a>

### `set_underline_mode(underline_mode: enum::LinkButton.UnderlineMode) → void`

[link_button.cpp, строка 168](../source/scene/5fb2fc59da3a47.html#f17)

Записывает значение свойства `underline`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f212aa81751b81"></a>

### `get_underline_mode() → enum::LinkButton.UnderlineMode`

[link_button.cpp, строка 177](../source/scene/5fb2fc59da3a47.html#f18)

Возвращает значение свойства `underline`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3b097d42b15d7"></a>

### `set_structured_text_bidi_override(parser: enum::TextServer.StructuredTextParser) → void`

[link_button.cpp, строка 87](../source/scene/5fb2fc59da3a47.html#f5)

Записывает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bab62e5d82604"></a>

### `get_structured_text_bidi_override() → enum::TextServer.StructuredTextParser`

[link_button.cpp, строка 118](../source/scene/5fb2fc59da3a47.html#f8)

Возвращает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d933d56d972e3"></a>

### `set_structured_text_bidi_override_options(args: Array) → void`

[link_button.cpp, строка 122](../source/scene/5fb2fc59da3a47.html#f9)

Записывает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1964c909961c3"></a>

### `get_structured_text_bidi_override_options() → Array`

[link_button.cpp, строка 128](../source/scene/5fb2fc59da3a47.html#f10)

Возвращает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/link_button.cpp](../source/scene/5fb2fc59da3a47.html)
