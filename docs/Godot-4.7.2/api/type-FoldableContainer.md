# FoldableContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FoldableContainer.xml)

Контейнер, который можно развернуть/свернуть.

Контейнер, который можно разворачивать/сворачивать, с заголовком, который может быть заполнен элементами управления, такими как кнопки. Такой контейнер также называется аккордеоном.
Заголовок может располагаться вверху или внизу контейнера. Контейнер можно развернуть или свернуть, щелкнув по заголовку или нажав `ui_accept` в состоянии фокуса. Дочерние элементы управления скрываются, когда контейнер свернут. Игнорирует дочерние элементы, не являющиеся элементами управления.
FoldableContainer можно сгруппировать с другими FoldableContainers таким образом, чтобы одновременно можно было открыть только один из них; см. `foldable_group` и [FoldableGroup](type-FoldableGroup.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-3e813b632f43ef"></a>

### `add_title_bar_control(control: Control) → void`

[foldable_container.cpp, строка 228](../source/scene/a432c08a031adb.html#f21)

Добавляет [Control](type-Control.md), который будет размещен рядом с заголовком контейнера, скрывая область, доступную для нажатия. Основное использование — добавление узлов [Button](type-Button.md), но это может быть любой [Control](type-Control.md).
Элемент управления будет добавлен как дочерний элемент этого контейнера и удален из предыдущего родителя, если необходимо. Элементы управления будут размещены выровненными по правому краю, причем первый добавленный элемент управления будет крайним левым.

<a id="entry-c0f31f62d396b9"></a>

### `expand() → void`

[foldable_container.cpp, строка 92](../source/scene/a432c08a031adb.html#f4)

Раскрывает контейнер и испускает сигнал `folding_changed`.

<a id="entry-a422579f5e8f3d"></a>

### `fold() → void`

[foldable_container.cpp, строка 87](../source/scene/a432c08a031adb.html#f3)

Складывает контейнер и испускает `folding_changed`.

<a id="entry-5c79e3bec6f59f"></a>

### `remove_title_bar_control(control: Control) → void`

[foldable_container.cpp, строка 238](../source/scene/a432c08a031adb.html#f22)

Удаляет [Control](type-Control.md), добавленный с помощью `add_title_bar_control`. Узел не освобождается автоматически, необходимо использовать `Node.queue_free`.

## Свойства

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для FoldableContainer.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-d38bf0d286e792"></a>

### `foldable_group`

Тип `FoldableGroup` · Запись `set_foldable_group` · Чтение `get_foldable_group`

[FoldableGroup](type-FoldableGroup.md), связанный с контейнером. Когда несколько узлов [FoldableContainer](type-FoldableContainer.md) разделяют одну и ту же группу, только один из них может быть развернут.

<a id="entry-d7dc378e9d33dd"></a>

### `folded`

Тип `bool` · Запись `set_folded` · Чтение `is_folded` · По умолчанию `false`

Если `true`, контейнер будет свернут и скроет все свои дочерние элементы.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами обработки текста. Если поле оставить пустым, будет использоваться текущая локаль.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `0`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для FoldableContainer.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · По умолчанию `""`

Текст заголовка контейнера.

<a id="entry-b2404aac96168b"></a>

### `title_alignment`

Тип `int` · Запись `set_title_alignment` · Чтение `get_title_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Горизонтальное выравнивание текста заголовка.

<a id="entry-00bbae8f8e29e5"></a>

### `title_position`

Тип `int` · Запись `set_title_position` · Чтение `get_title_position` · Перечисление `FoldableContainer.TitlePosition` · По умолчанию `0`

Позиция заголовка.

<a id="entry-7941032c4955bc"></a>

### `title_text_direction`

Тип `int` · Запись `set_title_text_direction` · Чтение `get_title_text_direction` · Перечисление `Control.TextDirection` · По умолчанию `0`

Направление написания текста заголовка.

<a id="entry-e6b8f1349b5d50"></a>

### `title_text_overrun_behavior`

Тип `int` · Запись `set_title_text_overrun_behavior` · Чтение `get_title_text_overrun_behavior` · Перечисление `TextServer.OverrunBehavior` · По умолчанию `0`

Определяет поведение заголовка, когда текст длиннее доступного места.

## Элементы темы

<a id="entry-151d705796e20e"></a>

### `collapsed_font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет шрифта заголовка в свернутом виде.

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цвет шрифта заголовка в развернутом виде.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет контура шрифта заголовка.

<a id="entry-12c4b806219beb"></a>

### `hover_font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет шрифта заголовка при наведении.

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `2`

Горизонтальное разделение между значком заголовка и текстом, а также между элементами управления строки заголовка.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура шрифта заголовка.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

Шрифт заголовка.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта заголовка.

<a id="entry-e1aef1cbb65cf6"></a>

### `expanded_arrow`

Категория темы `icon` · Тип `Texture2D`

Значок заголовка, используемый при раскрытии.

<a id="entry-cb90960e82f8ec"></a>

### `expanded_arrow_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок заголовка, используемый при раскрытии (для нижнего заголовка).

<a id="entry-1ad5a0e8e8cccc"></a>

### `folded_arrow`

Категория темы `icon` · Тип `Texture2D`

Значок заголовка, используемый в сложенном виде (для макетов слева направо).

<a id="entry-624ebc305463b0"></a>

### `folded_arrow_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок заголовка, используемый в свернутом виде (для макетов с справа налево).

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

Фон используется, когда [FoldableContainer](type-FoldableContainer.md) имеет фокус GUI. `focus` [StyleBox](type-StyleBox.md) отображается *над* базовым [StyleBox](type-StyleBox.md), поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы базовый [StyleBox](type-StyleBox.md) оставался видимым. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Фон по умолчанию для [FoldableContainer](type-FoldableContainer.md).

<a id="entry-0cdee7ab2676f2"></a>

### `title_collapsed_hover_panel`

Категория темы `style` · Тип `StyleBox`

Фон, используемый при попадании курсора мыши в область заголовка в свернутом состоянии.

<a id="entry-f6cef444f50a2c"></a>

### `title_collapsed_panel`

Категория темы `style` · Тип `StyleBox`

Фон по умолчанию для заголовка [FoldableContainer](type-FoldableContainer.md) в свернутом виде.

<a id="entry-ef8ef44b764888"></a>

### `title_hover_panel`

Категория темы `style` · Тип `StyleBox`

Фон, используемый при попадании курсора мыши в область заголовка при его развертывании.

<a id="entry-b7164fa1d38f81"></a>

### `title_panel`

Категория темы `style` · Тип `StyleBox`

Фон по умолчанию для заголовка [FoldableContainer](type-FoldableContainer.md) при раскрытии.

## Сигналы

<a id="entry-881a154db1035f"></a>

### `folding_changed(is_folded: bool)`

Выдается при складывании/раскладывании контейнера.

## Константы и перечисления

<a id="entry-557bdd62ccae45"></a>

### `POSITION_TOP`

Значение `0` · Перечисление `TitlePosition`

Размещает заголовок в верхней части контейнера.

<a id="entry-73f9ccfd6fa1a5"></a>

### `POSITION_BOTTOM`

Значение `1` · Перечисление `TitlePosition`

Заставляет заголовок отображаться внизу контейнера. Также делает все StyleBoxes перевернутыми по вертикали.

## Дополнительные методы в дампе Windows

<a id="entry-94f5e3cb6917ce"></a>

### `set_folded(folded: bool) → void`

[foldable_container.cpp, строка 97](../source/scene/a432c08a031adb.html#f5)

Записывает значение свойства `folded`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e484ff69a1176"></a>

### `is_folded() → bool`

[foldable_container.cpp, строка 115](../source/scene/a432c08a031adb.html#f6)

Возвращает значение свойства `folded`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c3595443344405"></a>

### `set_foldable_group(button_group: FoldableGroup) → void`

[foldable_container.cpp, строка 119](../source/scene/a432c08a031adb.html#f7)

Записывает значение свойства `foldable_group`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-effbd0cf20e942"></a>

### `get_foldable_group() → FoldableGroup`

[foldable_container.cpp, строка 140](../source/scene/a432c08a031adb.html#f8)

Возвращает значение свойства `foldable_group`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2e6acee8e632d"></a>

### `set_title(text: String) → void`

[foldable_container.cpp, строка 144](../source/scene/a432c08a031adb.html#f9)

Записывает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6c759ba4d234c"></a>

### `get_title() → String`

[foldable_container.cpp, строка 154](../source/scene/a432c08a031adb.html#f10)

Возвращает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-09751800bff81d"></a>

### `set_title_alignment(alignment: enum::HorizontalAlignment) → void`

[foldable_container.cpp, строка 158](../source/scene/a432c08a031adb.html#f11)

Записывает значение свойства `title_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3292911dae3c6f"></a>

### `get_title_alignment() → enum::HorizontalAlignment`

[foldable_container.cpp, строка 168](../source/scene/a432c08a031adb.html#f12)

Возвращает значение свойства `title_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[foldable_container.cpp, строка 172](../source/scene/a432c08a031adb.html#f13)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[foldable_container.cpp, строка 182](../source/scene/a432c08a031adb.html#f14)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-874c2dce7aa838"></a>

### `set_title_text_direction(text_direction: enum::Control.TextDirection) → void`

[foldable_container.cpp, строка 186](../source/scene/a432c08a031adb.html#f15)

Записывает значение свойства `title_text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-000e9b85ff80e5"></a>

### `get_title_text_direction() → enum::Control.TextDirection`

[foldable_container.cpp, строка 196](../source/scene/a432c08a031adb.html#f16)

Возвращает значение свойства `title_text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-642e0c7e694063"></a>

### `set_title_text_overrun_behavior(overrun_behavior: enum::TextServer.OverrunBehavior) → void`

[foldable_container.cpp, строка 200](../source/scene/a432c08a031adb.html#f17)

Записывает значение свойства `title_text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-302edabf8d7f46"></a>

### `get_title_text_overrun_behavior() → enum::TextServer.OverrunBehavior`

[foldable_container.cpp, строка 210](../source/scene/a432c08a031adb.html#f18)

Возвращает значение свойства `title_text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6dc9b1df9abee4"></a>

### `set_title_position(title_position: enum::FoldableContainer.TitlePosition) → void`

[foldable_container.cpp, строка 214](../source/scene/a432c08a031adb.html#f19)

Записывает значение свойства `title_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9582334c72f115"></a>

### `get_title_position() → enum::FoldableContainer.TitlePosition`

[foldable_container.cpp, строка 224](../source/scene/a432c08a031adb.html#f20)

Возвращает значение свойства `title_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/foldable_container.cpp](../source/scene/a432c08a031adb.html)
- [scene/gui/foldable_container.h](../source/scene/4ecde49984cec0.html)
