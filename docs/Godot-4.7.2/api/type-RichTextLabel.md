# RichTextLabel

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RichTextLabel.xml)

Элемент управления для отображения текста, который может содержать различные стили шрифтов, изображения и базовое форматирование.

Элемент управления для отображения текста, который может содержать пользовательские шрифты, изображения и базовое форматирование. [RichTextLabel](type-RichTextLabel.md) управляет ими как внутренним стеком тегов. Он также адаптируется к заданной ширине/высоте.
**Примечание:** `newline`, `push_paragraph`, `"\n"`, `"\r\n"`, тег `p` и теги выравнивания начинают новый абзац. Каждый абзац обрабатывается независимо, в своем собственном контексте BiDi. Если вы хотите принудительно перенести строку внутри абзаца, можно использовать любой другой символ разрыва строки, например, Form Feed (U+000C), Next Line (U+0085), Line Separator (U+2028).
**Примечание:** Присвоения `text` очищают стек тегов и восстанавливают его из содержимого свойства. Любые изменения, внесенные в `text`, удалят предыдущие изменения, внесенные из других ручных источников, таких как `append_text` и методы `push_*` / `pop`.
**Примечание:** RichTextLabel не поддерживает переплетенные теги BBCode. Например, вместо использования `**bold*bold italic**italic*` используйте `**bold*bold italic****italic*`.
**Примечание:** Функции `push_*/pop_*` не повлияют на BBCode.
**Примечание:** Пока `bbcode_enabled` включен, теги выравнивания, такие как `[center]`, будут иметь приоритет над настройкой `horizontal_alignment`, которая определяет выравнивание текста по умолчанию.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [BBCode in RichTextLabel](../manual/tutorials/ui/bbcode_in_richtextlabel.html)
- [Rich Text Label with BBCode Demo](https://godotengine.org/asset-library/asset/2774)
- [Operating System Testing Demo](https://godotengine.org/asset-library/asset/2789)

## Методы

<a id="entry-58495a89daf314"></a>

### `add_hr(width: int = 90, height: int = 2, color: Color = Color(1, 1, 1, 1), alignment: int = 1, width_in_percent: bool = true, height_in_percent: bool = false) → void`

[rich_text_label.cpp, строка 4424](../source/scene/7b1a5fbe91ef12.html#f92)

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Добавляет горизонтальную линию, которую можно использовать для разделения контента.
Если задан `width_in_percent`, `width` значения представляют собой проценты от ширины элемента управления, а не пиксели.
Если задан `height_in_percent, [param height` значения представляют собой проценты от ширины элемента управления, а не пиксели.

<a id="entry-4e048c3b9c401a"></a>

### `add_image(image: Texture2D, width: float = 0, height: float = 0, color: Color = Color(1, 1, 1, 1), inline_align: int = 5, region: Rect2 = Rect2(0, 0, 0, 0), key: Variant = null, pad: bool = false, tooltip: String = "", width_unit: int = 0, height_unit: int = 0, alt_text: String = "") → void`

[rich_text_label.cpp, строка 4465](../source/scene/7b1a5fbe91ef12.html#f93)

Аргумент `inline_align` · Перечисление `InlineAlignment`

Аргумент `width_unit` · Перечисление `RichTextLabel.ImageUnit`

Аргумент `height_unit` · Перечисление `RichTextLabel.ImageUnit`

Добавляет открывающие и закрывающие теги изображения в стек тегов, опционально указывая `width` и `height` для изменения размера изображения, `color` для тонирования изображения и `region` для использования только частей изображения.
Если `width` или `height` установлено на 0, размер изображения будет скорректирован с сохранением исходного соотношения сторон.
Если `width` и `height` не заданы, но задан `region`, будет использоваться прямоугольник области.
`key` — необязательный идентификатор, который можно использовать для изменения изображения с помощью `update_image`.
Если задан `pad`, и изображение меньше размера, указанного в `width` и `height`, вместо масштабирования добавляется отступ изображения, соответствующий размеру.
Параметры `width_unit` и `height_unit` определяют единицы измерения ширины и высоты изображения соответственно.
`alt_text` используется в качестве описания изображения для вспомогательных приложений.

<a id="entry-52480e2ec20ed4"></a>

### `add_text(text: String) → void`

[rich_text_label.cpp, строка 4275](../source/scene/7b1a5fbe91ef12.html#f89)

Добавляет необработанный текст, не прошедший анализ с помощью BBCode, в стек тегов.

<a id="entry-41022e8a0f67c4"></a>

### `append_text(bbcode: String) → void`

[rich_text_label.cpp, строка 5527](../source/scene/7b1a5fbe91ef12.html#f164)

Анализирует `bbcode` и добавляет теги в стек тегов по мере необходимости.
**Примечание:** Используя этот метод, вы не можете закрыть тег, который был открыт в предыдущем вызове `append_text`. Это делается для повышения производительности, особенно при обновлении больших RichTextLabels, поскольку перестроение всего BBCode каждый раз будет медленнее. Если вам абсолютно необходимо закрыть тег в будущем вызове метода, добавьте `text` вместо использования `append_text`.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[rich_text_label.cpp, строка 5307](../source/scene/7b1a5fbe91ef12.html#f143)

Очищает стек тегов, в результате чего метка ничего не отображает.
**Примечание:** Этот метод не влияет на `text`, и его содержимое снова отобразится, если метка будет перерисована. Однако установка `text` на пустую [String](type-String.md) также очищает стек.

<a id="entry-c6d0a516abe771"></a>

### `deselect() → void`

[rich_text_label.cpp, строка 7271](../source/scene/7b1a5fbe91ef12.html#f191)

Очищает текущий выбор.

<a id="entry-338d510211b3a5"></a>

### `get_character_line(character: int) → int`

[rich_text_label.cpp, строка 8213](../source/scene/7b1a5fbe91ef12.html#f244)

Возвращает номер строки указанной позиции символа. Номера строк и символов индексируются нулем.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или [signalfinished], чтобы определить, полностью ли загружен документ.

<a id="entry-d0860c0a22316e"></a>

### `get_character_paragraph(character: int) → int`

[rich_text_label.cpp, строка 8245](../source/scene/7b1a5fbe91ef12.html#f245)

Возвращает номер абзаца указанной позиции символа. Номера абзацев и символов индексируются нулем.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или [signalfinished], чтобы определить, полностью ли загружен документ.

<a id="entry-f2fc698f59cf8d"></a>

### `get_content_height() → int`

[rich_text_label.cpp, строка 7733](../source/scene/7b1a5fbe91ef12.html#f232)

Модификаторы `const`

Возвращает высоту содержимого.
**Примечание:** Этот метод всегда возвращает полный размер содержимого и не зависит от `visible_ratio` и `visible_characters`. Чтобы получить размер видимого содержимого, используйте `get_visible_content_rect`.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или `finished`, чтобы определить, полностью ли загружен документ.

<a id="entry-e827b7195c2c24"></a>

### `get_content_width() → int`

[rich_text_label.cpp, строка 7754](../source/scene/7b1a5fbe91ef12.html#f234)

Модификаторы `const`

Возвращает ширину содержимого.
**Примечание:** Этот метод всегда возвращает полный размер содержимого и не зависит от `visible_ratio` и `visible_characters`. Чтобы получить размер видимого содержимого, используйте `get_visible_content_rect`.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или `finished`, чтобы определить, полностью ли загружен документ.

<a id="entry-c0a04c25f1fbde"></a>

### `get_line_count() → int`

[rich_text_label.cpp, строка 6861](../source/scene/7b1a5fbe91ef12.html#f172)

Модификаторы `const`

Возвращает общее количество строк в тексте. Перенесённый текст считается за несколько строк.
**Примечание:** Если включено `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или `finished`, чтобы определить, полностью ли загружен документ.

<a id="entry-474dc9b93bc430"></a>

### `get_line_height(line: int) → int`

[rich_text_label.cpp, строка 7766](../source/scene/7b1a5fbe91ef12.html#f235)

Модификаторы `const`

Возвращает высоту строки, найденной по указанному индексу.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или `finished`, чтобы определить, полностью ли загружен документ.

<a id="entry-8dfa09ac2277b5"></a>

### `get_line_offset(line: int) → float`

[rich_text_label.cpp, строка 6832](../source/scene/7b1a5fbe91ef12.html#f170)

Возвращает вертикальное смещение строки, найденной по указанному индексу.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или [signalfinished], чтобы определить, полностью ли загружен документ.

<a id="entry-d3bdbc871b8cb1"></a>

### `get_line_range(line: int) → Vector2i`

[rich_text_label.cpp, строка 6873](../source/scene/7b1a5fbe91ef12.html#f173)

Возвращает индексы первого и последнего видимых символов для заданной `line` в виде [Vector2i](type-Vector2i.md).
**Примечание:** Если `visible_characters_behavior` установлен в `TextServer.VC_CHARS_BEFORE_SHAPING`, учитываются только видимые перенесенные строки.
**Примечание:** Если `threaded` включен, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или [signalfinished], чтобы определить, полностью ли загружен документ.

<a id="entry-7fb96c375fee83"></a>

### `get_line_width(line: int) → int`

[rich_text_label.cpp, строка 7784](../source/scene/7b1a5fbe91ef12.html#f236)

Модификаторы `const`

Возвращает ширину строки, найденной по указанному индексу.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или `finished`, чтобы определить, полностью ли загружен документ.

<a id="entry-0ae61e3a25ca1b"></a>

### `get_menu() → PopupMenu`

[rich_text_label.cpp, строка 7238](../source/scene/7b1a5fbe91ef12.html#f188)

Модификаторы `const`

Возвращает [PopupMenu](type-PopupMenu.md) этого [RichTextLabel](type-RichTextLabel.md). По умолчанию это меню отображается при щелчке правой кнопкой мыши по [RichTextLabel](type-RichTextLabel.md).
Вы можете добавлять пользовательские пункты меню или удалять стандартные. Убедитесь, что ваши идентификаторы не конфликтуют со стандартными (см. `MenuItems`). Например:



```gdscript
func _ready():
	var menu = get_menu()
	# Удалить пункт «Выбрать все» ("Select All").
	menu.remove_item(MENU_SELECT_ALL)
	# Добавить пользовательские элементы.
	menu.add_separator()
	menu.add_item("Duplicate Text", MENU_MAX + 1)
	# Подключить обратный звонок.
	menu.id_pressed.connect(_on_item_pressed)

func _on_item_pressed(id):
	if id == MENU_MAX + 1:
		add_text("\n" + get_parsed_text())
```




```csharp
public override void _Ready()
{
	var menu = GetMenu();
	// Удалить пункт «Выбрать все» ("Select All").
	menu.RemoveItem(RichTextLabel.MenuItems.SelectAll);
	// Добавить пользовательские элементы.
	menu.AddSeparator();
	menu.AddItem("Duplicate Text", RichTextLabel.MenuItems.Max + 1);
	// Подключить обратный звонок.
	menu.IdPressed += OnItemPressed;
}

public void OnItemPressed(int id)
{
	if (id == TextEdit.MenuItems.Max + 1)
	{
		AddText("\n" + GetParsedText());
	}
}
```



**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любого из его дочерних элементов, используйте их свойство `Window.visible`.

<a id="entry-b2bc7f7a253494"></a>

### `get_paragraph_count() → int`

[rich_text_label.cpp, строка 6792](../source/scene/7b1a5fbe91ef12.html#f167)

Модификаторы `const`

Возвращает общее количество абзацев (теги новых строк или `p` в текстовых тегах стека тегов). Рассматривает перенесенный текст как один абзац.

<a id="entry-92eaec5c4aed09"></a>

### `get_paragraph_offset(paragraph: int) → float`

[rich_text_label.cpp, строка 6851](../source/scene/7b1a5fbe91ef12.html#f171)

Возвращает вертикальное смещение абзаца, найденного по указанному индексу.
**Примечание:** Если включен `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или [signalfinished], чтобы определить, полностью ли загружен документ.

<a id="entry-e1aa6cb12daf09"></a>

### `get_parsed_text() → String`

[rich_text_label.cpp, строка 7438](../source/scene/7b1a5fbe91ef12.html#f205)

Модификаторы `const`

Возвращает текст без разметки BBCode.

<a id="entry-873863b29cf1ec"></a>

### `get_selected_text() → String`

[rich_text_label.cpp, строка 7249](../source/scene/7b1a5fbe91ef12.html#f190)

Модификаторы `const`

Возвращает текущий выделенный текст. Не включает BBCodes.

<a id="entry-e8e874d90f6a5c"></a>

### `get_selection_from() → int`

[rich_text_label.cpp, строка 7342](../source/scene/7b1a5fbe91ef12.html#f197)

Модификаторы `const`

Возвращает текущий индекс первого символа выделения, если выделение активно, в противном случае `-1`. Не включает BBCodes.

<a id="entry-93480f154bdc19"></a>

### `get_selection_line_offset() → float`

[rich_text_label.cpp, строка 7358](../source/scene/7b1a5fbe91ef12.html#f199)

Модификаторы `const`

Возвращает смещение вертикальной линии текущего выделения, если выделение активно, в противном случае `-1.0`.

<a id="entry-a793b0188a5c5f"></a>

### `get_selection_to() → int`

[rich_text_label.cpp, строка 7350](../source/scene/7b1a5fbe91ef12.html#f198)

Модификаторы `const`

Возвращает последний индекс символа текущего выделения, если выделение активно, в противном случае `-1`. Не включает BBCodes.

<a id="entry-929982940d5203"></a>

### `get_total_character_count() → int`

[rich_text_label.cpp, строка 8258](../source/scene/7b1a5fbe91ef12.html#f246)

Модификаторы `const`

Возвращает общее количество символов из текстовых тегов. Не включает BBCodes.

<a id="entry-3cd28db7e84358"></a>

### `get_v_scroll_bar() → VScrollBar`

[rich_text_label.h, строка 928](../source/scene/f8687d43a30fbe.html#f35)

Возвращает вертикальную полосу прокрутки.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-42fe8dbd8c946f"></a>

### `get_visible_content_rect() → Rect2i`

[rich_text_label.cpp, строка 7750](../source/scene/7b1a5fbe91ef12.html#f233)

Модификаторы `const`

Возвращает ограничивающий прямоугольник видимого содержимого.
**Примечание:** Этот метод возвращает правильное значение только после рисования метки.



```gdscript
extends RichTextLabel

@export var background_panel: Panel

func _ready():
	await draw
	background_panel.position = get_visible_content_rect().position
	background_panel.size = get_visible_content_rect().size
```




```csharp
public partial class TestLabel : RichTextLabel
{
	[Export]
	public Panel BackgroundPanel { get; set; }

	public override async void _Ready()
	{
		await ToSignal(this, Control.SignalName.Draw);
		BackgroundGPanel.Position = GetVisibleContentRect().Position;
		BackgroundPanel.Size = GetVisibleContentRect().Size;
	}
}
```

<a id="entry-aa228498850c49"></a>

### `get_visible_line_count() → int`

[rich_text_label.cpp, строка 6893](../source/scene/7b1a5fbe91ef12.html#f174)

Модификаторы `const`

Возвращает количество видимых строк.
**Примечание:** Этот метод возвращает правильное значение только после отрисовки метки.
**Примечание:** Если включен параметр `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или `finished`, чтобы определить, полностью ли загружен документ.

<a id="entry-5efc206d1ebb39"></a>

### `get_visible_paragraph_count() → int`

[rich_text_label.cpp, строка 6796](../source/scene/7b1a5fbe91ef12.html#f168)

Модификаторы `const`

Возвращает количество видимых абзацев. Абзац считается видимым, если видна хотя бы одна его строка.
**Примечание:** Этот метод возвращает корректное значение только после отрисовки метки.
**Примечание:** Если включен параметр `threaded`, этот метод возвращает значение для загруженной части документа. Используйте `is_finished` или `finished`, чтобы определить, полностью ли загружен документ.

<a id="entry-ad40713f77d8b2"></a>

### `install_effect(effect: Variant) → void`

[rich_text_label.cpp, строка 7716](../source/scene/7b1a5fbe91ef12.html#f230)

Устанавливает пользовательский эффект. Это также можно сделать в Инспекторе через свойство `custom_effects`. `effect` должен быть допустимым [RichTextEffect](type-RichTextEffect.md).
**Пример:** Со следующим скриптом, расширяющим [RichTextEffect](type-RichTextEffect.md):


```
# effect.gd
class_name MyCustomEffect
extends RichTextEffect

var bbcode = "my_custom_effect"

# ...
```


Вышеуказанный эффект можно установить в [RichTextLabel](type-RichTextLabel.md) из скрипта:


```
# rich_text_label.gd
extends RichTextLabel

func _ready():
	install_effect(MyCustomEffect.new())

	# Альтернативный вариант, если не используется `class_name` в скрипте, расширяющем RichTextEffect:
	install_effect(preload("res://effect.gd").new())
```

<a id="entry-90a38aed9d6772"></a>

### `invalidate_paragraph(paragraph: int) → bool`

[rich_text_label.cpp, строка 4766](../source/scene/7b1a5fbe91ef12.html#f98)

Делает недействительным `paragraph` и все последующие кэши абзацев.

<a id="entry-8416ecbae85964"></a>

### `is_finished() → bool`

[rich_text_label.cpp, строка 4026](../source/scene/7b1a5fbe91ef12.html#f77)

Модификаторы `const`

Делает недействительным `paragraph` и все последующие абзацы кэша. Если `threaded` включен, возвращает `true`, если фоновый поток завершил обработку текста, в противном случае всегда возвращает `true`.

<a id="entry-26eb7c944cfb92"></a>

### `is_menu_visible() → bool`

[rich_text_label.cpp, строка 7245](../source/scene/7b1a5fbe91ef12.html#f189)

Модификаторы `const`

Возвращает, видимо ли меню. Используйте это вместо `get_menu().visible` для повышения производительности (чтобы избежать создания меню).

<a id="entry-9835776051b434"></a>

### `is_ready() → bool`

Модификаторы `const`

Делает недействительным `paragraph` и все последующие абзацы кэша. Если `threaded` включен, возвращает `true`, если фоновый поток завершил обработку текста, в противном случае всегда возвращает `true`.

**deprecated** Вместо этого используйте `is_finished`.

<a id="entry-1a6723c637715c"></a>

### `menu_option(option: int) → void`

[rich_text_label.cpp, строка 8383](../source/scene/7b1a5fbe91ef12.html#f253)

Выполняет заданное действие, определенное в перечислении `MenuItems`.

<a id="entry-e4846f8e62c92b"></a>

### `newline() → void`

Добавляет тег новой строки в стек тегов.

<a id="entry-1516a463885cc7"></a>

### `parse_bbcode(bbcode: String) → void`

[rich_text_label.cpp, строка 5454](../source/scene/7b1a5fbe91ef12.html#f160)

Версия назначения `append_text`. Очищает стек тегов и вставляет новый контент.

<a id="entry-f612c308831c07"></a>

### `parse_expressions_for_values(expressions: PackedStringArray) → Dictionary`

[rich_text_label.cpp, строка 8416](../source/scene/7b1a5fbe91ef12.html#f255)

Анализирует параметр BBCode `expressions` в словарь.

<a id="entry-d1749dbe135c08"></a>

### `pop() → void`

[rich_text_label.cpp, строка 5261](../source/scene/7b1a5fbe91ef12.html#f140)

Завершает текущий тег. Используйте после методов `push_*`, чтобы вручную закрыть BBCodes. Не требуется следовать за методами `add_*`.

<a id="entry-d3a7986d5efee8"></a>

### `pop_all() → void`

[rich_text_label.cpp, строка 5299](../source/scene/7b1a5fbe91ef12.html#f142)

Завершает все теги, открытые методами `push_*`.

<a id="entry-bcfb28bf1461cf"></a>

### `pop_context() → void`

[rich_text_label.cpp, строка 5276](../source/scene/7b1a5fbe91ef12.html#f141)

Завершает теги, открытые после последнего вызова `push_context` (включая маркер контекста), или все теги, если в стеке нет маркера контекста.

<a id="entry-98ec7eaabd47cb"></a>

### `push_bgcolor(bgcolor: Color) → void`

[rich_text_label.cpp, строка 5125](../source/scene/7b1a5fbe91ef12.html#f128)

Добавляет тег `[bgcolor]` в стек тегов.
**Примечание:** По умолчанию к фоновому цвету применен отступ, который контролируется с помощью `text_highlight_h_padding` и `text_highlight_v_padding`. Это может привести к перекрывающимся выделениям, если фоновые цвета размещены на соседних строках/столбцах, поэтому рассмотрите возможность установки этих элементов темы на `0`, если вы хотите этого избежать.

<a id="entry-fbf0db64774beb"></a>

### `push_bold() → void`

[rich_text_label.cpp, строка 4870](../source/scene/7b1a5fbe91ef12.html#f105)

Добавляет тег `[bgcolor]` в стек тегов.

<a id="entry-0b02d5f0fb1572"></a>

### `push_bold_italics() → void`

[rich_text_label.cpp, строка 4877](../source/scene/7b1a5fbe91ef12.html#f106)

Добавляет тег `[font]` с полужирным курсивным шрифтом в стек тегов.

<a id="entry-425f9dab80c063"></a>

### `push_cell() → void`

[rich_text_label.cpp, строка 5237](../source/scene/7b1a5fbe91ef12.html#f138)

Добавляет тег `[cell]` в стек тегов. Должен находиться внутри тега `[table]`. Подробности см. в `push_table`. Используйте `set_table_column_expand` для установки коэффициента расширения столбца, `set_cell_border_color` для установки границы ячейки, `set_cell_row_background_color` для установки фона ячейки, `set_cell_size_override` для переопределения размера ячейки и `set_cell_padding` для установки отступа.

<a id="entry-b6e86ec24093d6"></a>

### `push_color(color: Color) → void`

[rich_text_label.cpp, строка 4916](../source/scene/7b1a5fbe91ef12.html#f111)

Добавляет тег `[color]` в стек тегов.

<a id="entry-9f0e354e0799e7"></a>

### `push_context() → void`

[rich_text_label.cpp, строка 5158](../source/scene/7b1a5fbe91ef12.html#f131)

Добавляет маркер контекста в стек тегов. См. `pop_context`.

<a id="entry-eee1c41a45743a"></a>

### `push_customfx(effect: RichTextEffect, env: Dictionary) → void`

[rich_text_label.cpp, строка 5145](../source/scene/7b1a5fbe91ef12.html#f130)

Добавляет пользовательский тег эффекта в стек тегов. Эффект не обязательно должен быть в `custom_effects`. Окружение напрямую передается эффекту.

<a id="entry-3eb25d41f5d45c"></a>

### `push_dropcap(string: String, font: Font, size: int, dropcap_margins: Rect2 = Rect2(0, 0, 0, 0), color: Color = Color(1, 1, 1, 1), outline_size: int = 0, outline_color: Color = Color(0, 0, 0, 0)) → void`

[rich_text_label.cpp, строка 4789](../source/scene/7b1a5fbe91ef12.html#f99)

Добавляет тег `[dropcap]` в стек тегов. Буквица (опущенная прописная буква) — декоративный элемент в начале абзаца, превышающий по размеру остальной текст.

<a id="entry-8e19118130b645"></a>

### `push_fgcolor(fgcolor: Color) → void`

[rich_text_label.cpp, строка 5135](../source/scene/7b1a5fbe91ef12.html#f129)

Добавляет тег `[fgcolor]` в стек тегов.
**Примечание:** Цвет переднего плана имеет отступ по умолчанию, который контролируется с помощью `text_highlight_h_padding` и `text_highlight_v_padding`. Это может привести к перекрывающимся выделениям, если цвета переднего плана размещены на соседних строках/столбцах, поэтому рассмотрите возможность установки этих элементов темы на `0`, если вы хотите этого избежать.

<a id="entry-7b3c06e68b9f25"></a>

### `push_font(font: Font, font_size: int = 0) → void`

[rich_text_label.cpp, строка 4841](../source/scene/7b1a5fbe91ef12.html#f102)

Добавляет тег `[font]` в стек тегов. Переопределяет шрифты по умолчанию на время его действия.
Передача `0` в `font_size` будет использовать существующий размер шрифта по умолчанию.

<a id="entry-9164aed368ef7d"></a>

### `push_font_size(font_size: int) → void`

[rich_text_label.cpp, строка 4896](../source/scene/7b1a5fbe91ef12.html#f109)

Добавляет тег `[font_size]` в стек тегов. Переопределяет размер шрифта по умолчанию на время его действия.

<a id="entry-54154468c8f756"></a>

### `push_hint(description: String) → void`

[rich_text_label.cpp, строка 5023](../source/scene/7b1a5fbe91ef12.html#f120)

Добавляет тег `[hint]` в стек тегов. То же, что и BBCode `[hint=something]{text}[/hint]`.

<a id="entry-40df5715fde780"></a>

### `push_indent(level: int) → void`

[rich_text_label.cpp, строка 4974](../source/scene/7b1a5fbe91ef12.html#f116)

Добавляет тег `[indent]` в стек тегов. Умножает `level` на текущий `tab_size` для определения новой длины поля.

<a id="entry-7ef2dd3facd815"></a>

### `push_italics() → void`

[rich_text_label.cpp, строка 4883](../source/scene/7b1a5fbe91ef12.html#f107)

Добавляет тег `[font]` с курсивным шрифтом в стек тегов. Это то же самое, что добавить тег `*`, если в данный момент он не находится в теге `**`.

<a id="entry-6597526f76f1c8"></a>

### `push_language(language: String) → void`

[rich_text_label.cpp, строка 5013](../source/scene/7b1a5fbe91ef12.html#f119)

Добавляет языковой код, используемый для алгоритма формирования текста и функций шрифтов Open-Type.

<a id="entry-9f636c948b346d"></a>

### `push_list(level: int, type: int, capitalize: bool, bullet: String = "•") → void`

[rich_text_label.cpp, строка 4986](../source/scene/7b1a5fbe91ef12.html#f117)

Аргумент `type` · Перечисление `RichTextLabel.ListType`

Добавляет тег `[ol]` или `[ul]` в стек тегов. Умножает `level` на текущий `tab_size` для определения новой длины поля.

<a id="entry-395803bdcba9d6"></a>

### `push_meta(data: Variant, underline_mode: int = 1, tooltip: String = "") → void`

[rich_text_label.cpp, строка 5001](../source/scene/7b1a5fbe91ef12.html#f118)

keywords `push_url`

Аргумент `underline_mode` · Перечисление `RichTextLabel.MetaUnderline`

Добавляет метатег (meta tag) в стек тегов. Аналогично BBCode `[url=something]{text}[/url]`, но поддерживает не-[String](type-String.md) типы метаданных.
Если `meta_underlined` равно `true`, метатеги отображают подчеркивание. Это поведение можно настроить с помощью `underline_mode`.
**Примечание:** Метатеги по умолчанию ничего не делают при щелчке. Чтобы назначить поведение при щелчке, подключите `meta_clicked` к функции, которая вызывается при щелчке по метатегу.

<a id="entry-2be1f608cc5760"></a>

### `push_mono() → void`

[rich_text_label.cpp, строка 4890](../source/scene/7b1a5fbe91ef12.html#f108)

Добавляет тег `[font]` с моноширинным шрифтом в стек тегов.

<a id="entry-ecd282bc6f5c59"></a>

### `push_normal() → void`

[rich_text_label.cpp, строка 4864](../source/scene/7b1a5fbe91ef12.html#f104)

Добавляет тег `[font]` с обычным шрифтом в стек тегов.

<a id="entry-4d1b94da5734e8"></a>

### `push_outline_color(color: Color) → void`

[rich_text_label.cpp, строка 4926](../source/scene/7b1a5fbe91ef12.html#f112)

Добавляет тег `[outline_color]` в стек тегов. Добавляет контур текста на его длительность.

<a id="entry-7f5ca2fbc9fcd0"></a>

### `push_outline_size(outline_size: int) → void`

[rich_text_label.cpp, строка 4906](../source/scene/7b1a5fbe91ef12.html#f110)

Добавляет тег `[outline_size]` в стек тегов. Переопределяет размер контура текста по умолчанию на его длительность.

<a id="entry-dae23c0726a64a"></a>

### `push_paragraph(alignment: int, base_direction: int = 0, language: String = "", st_parser: int = 0, justification_flags: int = 163, tab_stops: PackedFloat32Array = PackedFloat32Array()) → void`

[rich_text_label.cpp, строка 4958](../source/scene/7b1a5fbe91ef12.html#f115)

Аргумент `alignment` · Перечисление `HorizontalAlignment`

Аргумент `base_direction` · Перечисление `Control.TextDirection`

Аргумент `st_parser` · Перечисление `TextServer.StructuredTextParser`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Добавляет тег `[p]` в стек тегов.

<a id="entry-6749431376596a"></a>

### `push_strikethrough(color: Color = Color(0, 0, 0, 0)) → void`

[rich_text_label.cpp, строка 4947](../source/scene/7b1a5fbe91ef12.html#f114)

Добавляет тег `[s]` в стек тегов. Если значение альфа-канала `color` равно `0.0`, используется цвет текущего шрифта с альфа-каналом, умноженным на `strikethrough_alpha`.

<a id="entry-67e4aa33782440"></a>

### `push_table(columns: int, inline_align: int = 0, align_to_row: int = -1, name: String = "") → void`

[rich_text_label.cpp, строка 5033](../source/scene/7b1a5fbe91ef12.html#f121)

Аргумент `inline_align` · Перечисление `InlineAlignment`

Добавляет тег `[table=columns,inline_align]` в стек тегов. Используйте `set_table_column_expand` для установки коэффициента расширения столбцов. Используйте `push_cell` для добавления ячеек. `name` используется в качестве имени таблицы для вспомогательных приложений.

<a id="entry-53769fab63a73c"></a>

### `push_underline(color: Color = Color(0, 0, 0, 0)) → void`

[rich_text_label.cpp, строка 4936](../source/scene/7b1a5fbe91ef12.html#f113)

Добавляет тег `[u]` в стек тегов. Если значение альфа-канала `color` равно `0.0`, используется цвет текущего шрифта с альфа-каналом, умноженным на `underline_alpha`.

<a id="entry-d47af6d3e21e99"></a>

### `reload_effects() → void`

[rich_text_label.cpp, строка 7725](../source/scene/7b1a5fbe91ef12.html#f231)

Перезагружает пользовательские эффекты. Полезно, когда `custom_effects` изменяется вручную.

<a id="entry-43d28b2d6c8d84"></a>

### `remove_paragraph(paragraph: int, no_invalidate: bool = false) → bool`

[rich_text_label.cpp, строка 4662](../source/scene/7b1a5fbe91ef12.html#f97)

Удаляет абзац содержимого из метки. Возвращает `true`, если абзац существует.
Аргумент `paragraph` — это индекс абзаца для удаления, он может принимать значения в интервале `[0, get_paragraph_count() - 1]`.
Если `no_invalidate` установлен в `true`, кэш для последующих абзацев не становится недействительным. Используйте его для более быстрых обновлений, если удаленный абзац полностью автономен (не имеет незакрытых тегов) или этот вызов является частью сложной операции редактирования и `invalidate_paragraph` будет вызван в конце операции.

<a id="entry-70866ca396a898"></a>

### `scroll_to_line(line: int) → void`

[rich_text_label.cpp, строка 6805](../source/scene/7b1a5fbe91ef12.html#f169)

Прокручивает верхнюю строку окна для соответствия `line`.

<a id="entry-c2b88f15d46717"></a>

### `scroll_to_paragraph(paragraph: int) → void`

[rich_text_label.cpp, строка 6779](../source/scene/7b1a5fbe91ef12.html#f166)

Прокручивает верхнюю строку окна до соответствия первой строке `paragraph`.

<a id="entry-ed955913a7fcd1"></a>

### `scroll_to_selection() → void`

[rich_text_label.cpp, строка 6771](../source/scene/7b1a5fbe91ef12.html#f165)

Прокручивает к началу текущего выделения.

<a id="entry-83efeecc51cf6a"></a>

### `select_all() → void`

[rich_text_label.cpp, строка 7277](../source/scene/7b1a5fbe91ef12.html#f192)

Выделить весь текст.
Если `selection_enabled` равно `false`, выделение не произойдет.

<a id="entry-b352a8c1cf4d76"></a>

### `set_cell_border_color(color: Color) → void`

[rich_text_label.cpp, строка 5203](../source/scene/7b1a5fbe91ef12.html#f135)

Устанавливает цвет границы ячейки таблицы.

<a id="entry-b556800b05c352"></a>

### `set_cell_padding(padding: Rect2) → void`

[rich_text_label.cpp, строка 5226](../source/scene/7b1a5fbe91ef12.html#f137)

Устанавливает внутренние отступы ячейки таблицы.

<a id="entry-40f85be16ed82d"></a>

### `set_cell_row_background_color(odd_row_bg: Color, even_row_bg: Color) → void`

[rich_text_label.cpp, строка 5191](../source/scene/7b1a5fbe91ef12.html#f134)

Задает цвет ячейки таблицы. Можно указать отдельные цвета для чередующихся строк.

<a id="entry-2f90c44569d0ce"></a>

### `set_cell_size_override(min_size: Vector2, max_size: Vector2) → void`

[rich_text_label.cpp, строка 5214](../source/scene/7b1a5fbe91ef12.html#f136)

Устанавливает минимальные и максимальные значения размера ячейки таблицы.

<a id="entry-d7bfad9ab6d677"></a>

### `set_table_column_expand(column: int, expand: bool, ratio: int = 1, shrink: bool = true) → void`

[rich_text_label.cpp, строка 5167](../source/scene/7b1a5fbe91ef12.html#f132)

Редактирует параметры расширения выбранного столбца. Если `expand` имеет значение `true`, столбец расширяется пропорционально своему коэффициенту расширения по сравнению с коэффициентами других столбцов.
Например, 2 столбца с коэффициентами 3 и 4 плюс 70 пикселей доступной ширины расширятся на 30 и 40 пикселей соответственно.
Если `expand` имеет значение `false`, столбец не будет вносить вклад в общий коэффициент.

<a id="entry-e7db775e7800a7"></a>

### `set_table_column_name(column: int, name: String) → void`

[rich_text_label.cpp, строка 5180](../source/scene/7b1a5fbe91ef12.html#f133)

Задает имя столбца таблицы для вспомогательных приложений.

<a id="entry-1b803f09fd0b38"></a>

### `update_image(key: Variant, mask: int, image: Texture2D, width: float = 0, height: float = 0, color: Color = Color(1, 1, 1, 1), inline_align: int = 5, region: Rect2 = Rect2(0, 0, 0, 0), pad: bool = false, tooltip: String = "", width_unit: int = 0, height_unit: int = 0) → void`

[rich_text_label.cpp, строка 4509](../source/scene/7b1a5fbe91ef12.html#f94)

Аргумент `mask` · Перечисление `RichTextLabel.ImageUpdateMask` · Битовая маска `true`

Аргумент `inline_align` · Перечисление `InlineAlignment`

Аргумент `width_unit` · Перечисление `RichTextLabel.ImageUnit`

Аргумент `height_unit` · Перечисление `RichTextLabel.ImageUnit`

Обновляет существующие изображения с ключом `key`. Обновляются только свойства, указанные битами `mask`. См. `add_image`.

## Свойства

<a id="entry-0cf5b539fb4199"></a>

### `autowrap_mode`

Тип `int` · Запись `set_autowrap_mode` · Чтение `get_autowrap_mode` · Перечисление `TextServer.AutowrapMode` · По умолчанию `3`

Если установлено значение, отличное от `TextServer.AUTOWRAP_OFF`, текст переносится внутри ограничивающего прямоугольника узла.
**Примечание:** Для корректной работы RichTextLabel с включенным автопереносом и `fit_content` необходимо задать пользовательскую максимальную ширину, либо через собственный `Control.custom_maximum_size` RichTextLabel, либо в результате распространения максимального размера от родительского элемента управления с включенным `Control.propagate_maximum_size`.

<a id="entry-ab9339285c0ddd"></a>

### `autowrap_trim_flags`

Тип `int` · Запись `set_autowrap_trim_flags` · Чтение `get_autowrap_trim_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true` · По умолчанию `192`

Флаги обрезки пространства автопереноса. См. `TextServer.BREAK_TRIM_START_EDGE_SPACES` и `TextServer.BREAK_TRIM_END_EDGE_SPACES` для получения дополнительной информации.

<a id="entry-d6017dd112479a"></a>

### `bbcode_enabled`

Тип `bool` · Запись `set_use_bbcode` · Чтение `is_using_bbcode` · По умолчанию `false`

Если `true`, метка использует форматирование BBCode.
**Примечание:** Это влияет только на содержимое `text`, а не на стек тегов.

<a id="entry-d9f7b0a7b24b87"></a>

### `clip_contents`

Тип `bool` · Запись `set_clip_contents` · Чтение `is_clipping_contents` · Переопределяет `Control` · По умолчанию `true`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для RichTextLabel.

Включает, следует ли обрезать отрисовку дочерних элементов на основе [CanvasItem](type-CanvasItem.md) до прямоугольника этого элемента управления. Если `true`, части дочернего элемента, которые будут видны за пределами прямоугольника этого элемента управления, не будут отрисовываться и не будут получать входные данные.

<a id="entry-6bba396e881881"></a>

### `context_menu_enabled`

Тип `bool` · Запись `set_context_menu_enabled` · Чтение `is_context_menu_enabled` · По умолчанию `false`

Если `true`, щелчок правой кнопкой мыши отображает контекстное меню.

<a id="entry-c32f09b898b648"></a>

### `custom_effects`

Тип `Array` · Запись `set_effects` · Чтение `get_effects` · По умолчанию `[]`

Установленные в данный момент пользовательские эффекты. Это массив [RichTextEffect](type-RichTextEffect.md).
Чтобы добавить пользовательский эффект, удобнее использовать `install_effect`.

<a id="entry-13ca6f023788be"></a>

### `deselect_on_focus_loss_enabled`

Тип `bool` · Запись `set_deselect_on_focus_loss_enabled` · Чтение `is_deselect_on_focus_loss_enabled` · По умолчанию `true`

Если `true`, выделенный текст будет снят с выделения при потере фокуса.

<a id="entry-bee04abf1d645c"></a>

### `drag_and_drop_selection_enabled`

Тип `bool` · Запись `set_drag_and_drop_selection_enabled` · Чтение `is_drag_and_drop_selection_enabled` · По умолчанию `true`

Если `true`, разрешено перетаскивание выделенного текста.

<a id="entry-837c671b7f90ab"></a>

### `fit_content`

Тип `bool` · Запись `set_fit_content` · Чтение `is_fit_content_enabled` · По умолчанию `false`

Если `true`, минимальный размер Label'а будет автоматически обновлен в соответствии с ее содержимым, что соответствует поведению [Label](type-Label.md).
**Примечание:** Для корректной работы RichTextLabel с включенным автопереносом и `fit_content` необходимо настроить пользовательскую максимальную ширину, либо с помощью собственного `Control.custom_maximum_size` RichTextLabel, либо в результате распространения максимального размера от родительского элемента управления с включенным `Control.propagate_maximum_size`.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `3`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для RichTextLabel.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-9ad6e77ae5d455"></a>

### `hint_underlined`

Тип `bool` · Запись `set_hint_underline` · Чтение `is_hint_underlined` · По умолчанию `true`

Если `true`, метка подчеркивает теги подсказок, такие как `[hint=description]{text}[/hint]`.

<a id="entry-e2e9d3268380e2"></a>

### `horizontal_alignment`

Тип `int` · Запись `set_horizontal_alignment` · Чтение `get_horizontal_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Управляет горизонтальным выравниванием текста. Поддерживает выравнивание по левому краю, по центру, по правому краю и заполнение (также известное как выравнивание по ширине).

<a id="entry-320cca7f3c7f59"></a>

### `justification_flags`

Тип `int` · Запись `set_justification_flags` · Чтение `get_justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true` · По умолчанию `163`

Правила выравнивания заливки линий.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

<a id="entry-bbf0aea3e5deda"></a>

### `meta_underlined`

Тип `bool` · Запись `set_meta_underline` · Чтение `is_meta_underlined` · По умолчанию `true` · keywords `url_underlined`

Если `true`, метка подчеркивает метатеги, такие как `[url]{text}[/url]`. Эти теги могут вызывать функцию при щелчке, если `meta_clicked` подключен к функции.

<a id="entry-946b915e3e26f6"></a>

### `progress_bar_delay`

Тип `int` · Запись `set_progress_bar_delay` · Чтение `get_progress_bar_delay` · По умолчанию `1000`

Задержка, после которой отображается индикатор выполнения загрузки, в миллисекундах. Установите `-1`, чтобы полностью отключить индикатор выполнения.
**Примечание:** Индикатор выполнения отображается только если включен `threaded`.

<a id="entry-b1a6f50bc96f8d"></a>

### `scroll_active`

Тип `bool` · Запись `set_scroll_active` · Чтение `is_scroll_active` · По умолчанию `true`

Если `true`, полоса прокрутки видна. Установка этого значения в `false` не блокирует прокрутку полностью. См. `scroll_to_line`.

<a id="entry-76c59ad3a5f5ac"></a>

### `scroll_following`

Тип `bool` · Запись `set_scroll_follow` · Чтение `is_scroll_following` · По умолчанию `false`

Если `true`, окно прокручивается вниз для автоматического отображения нового содержимого.

<a id="entry-f29b99109efcd9"></a>

### `scroll_following_visible_characters`

Тип `bool` · Запись `set_scroll_follow_visible_characters` · Чтение `is_scroll_following_visible_characters` · По умолчанию `false`

Если `true`, окно прокручивается для отображения последней видимой строки при изменении `visible_characters` или `visible_ratio`.

<a id="entry-f7cb5eca113ba2"></a>

### `selection_enabled`

Тип `bool` · Запись `set_selection_enabled` · Чтение `is_selection_enabled` · По умолчанию `false`

Если`true`, метка позволяет выделить текст.

<a id="entry-8a34837f8d392c"></a>

### `shortcut_keys_enabled`

Тип `bool` · Запись `set_shortcut_keys_enabled` · Чтение `is_shortcut_keys_enabled` · По умолчанию `true`

Если `true`, сочетания клавиш для пунктов контекстного меню включены, даже если контекстное меню отключено.

<a id="entry-7e0bd36a6849d9"></a>

### `structured_text_bidi_override`

Тип `int` · Запись `set_structured_text_bidi_override` · Чтение `get_structured_text_bidi_override` · Перечисление `TextServer.StructuredTextParser` · По умолчанию `0`

Установите переопределение алгоритма BiDi для структурированного текста.

<a id="entry-01c76e8b24592c"></a>

### `structured_text_bidi_override_options`

Тип `Array` · Запись `set_structured_text_bidi_override_options` · Чтение `get_structured_text_bidi_override_options` · По умолчанию `[]`

Установите дополнительные параметры для переопределения BiDi.

<a id="entry-5f12ad8a235693"></a>

### `tab_size`

Тип `int` · Запись `set_tab_size` · Чтение `get_tab_size` · По умолчанию `4`

Количество пробелов, связанных с длиной одной табуляции. Не влияет на `\t` в текстовых тегах, только на теги отступов.

<a id="entry-385596be9c7c3a"></a>

### `tab_stops`

Тип `PackedFloat32Array` · Запись `set_tab_stops` · Чтение `get_tab_stops` · По умолчанию `PackedFloat32Array()`

Выравнивает текст по указанным позициям табуляции.

<a id="entry-567ed06344a635"></a>

### `text`

Тип `String` · Запись `set_text` · Чтение `get_text` · По умолчанию `""`

Текст label в формате BBCode. Не отражает ручные изменения внутреннего стека тегов. Стирает изменения, внесенные другими методами при редактировании.
**Примечание:** Если `bbcode_enabled` имеет значение `true`, не рекомендуется использовать оператор `+=` с `text` (например, `text += "some string"`), так как он заменяет весь текст и может вызвать замедление. Он также сотрет весь BBCode, добавленный в стек с помощью методов `push_*`. Вместо этого используйте `append_text` для добавления текста, если только вам не нужно закрыть тег, открытый в более раннем вызове метода.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `Control.TextDirection` · По умолчанию `0`

Направление написания базового текста.

<a id="entry-fd8778df0fa413"></a>

### `threaded`

Тип `bool` · Запись `set_threaded` · Чтение `is_threaded` · По умолчанию `false`

Если `true`, обработка текста выполняется в фоновом потоке.

<a id="entry-209b379f36591c"></a>

### `vertical_alignment`

Тип `int` · Запись `set_vertical_alignment` · Чтение `get_vertical_alignment` · Перечисление `VerticalAlignment` · По умолчанию `0`

Управляет вертикальным выравниванием текста. Поддерживает верх, центр, низ и заполнение.

<a id="entry-d0ac8b9967e2d7"></a>

### `visible_characters`

Тип `int` · Запись `set_visible_characters` · Чтение `get_visible_characters` · По умолчанию `-1`

Количество отображаемых символов. Если задано значение `-1`, отображаются все символы. Это может быть полезно при анимации текста, появляющегося в диалоговом окне.
**Примечание:** Установка этого свойства соответствующим образом обновляет `visible_ratio`.
**Примечание:** Символы считаются кодовыми точками Unicode. Одна видимая графема может содержать несколько кодовых точек (например, некоторые эмодзи используют три кодовые точки). Одна кодовая точка может содержать два символа UTF-16, которые используются в строках C#.

<a id="entry-429bee54f01188"></a>

### `visible_characters_behavior`

Тип `int` · Запись `set_visible_characters_behavior` · Чтение `get_visible_characters_behavior` · Перечисление `TextServer.VisibleCharactersBehavior` · По умолчанию `0`

Поведение обрезки, когда задано `visible_characters` или `visible_ratio`.

<a id="entry-cc3f93bacb4da6"></a>

### `visible_ratio`

Тип `float` · Запись `set_visible_ratio` · Чтение `get_visible_ratio` · По умолчанию `1.0`

Доля символов для отображения относительно общего числа символов (см. `get_total_character_count`). Если установлено значение `1.0`, отображаются все символы. Если установлено значение `0.5`, отображается только половина символов. Это может быть полезно при анимации текста, появляющегося в диалоговом окне.
**Примечание:** Установка этого свойства соответствующим образом обновляет `visible_characters`.

## Элементы темы

<a id="entry-51521be8d7cac1"></a>

### `default_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет текста по умолчанию.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста по умолчанию.

<a id="entry-b53d2ecfe190c8"></a>

### `font_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет выделенного текста, используемый, когда `selection_enabled` равен `true`. Если равен `Color(0, 0, 0, 0)`, он будет проигнорирован.

<a id="entry-a903a9e2de4d3c"></a>

### `font_shadow_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет тени шрифта.

<a id="entry-929a88446ff67d"></a>

### `selection_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.1, 0.1, 1, 0.8)`

Цвет поля выбора.

<a id="entry-ac950140a6890a"></a>

### `table_border`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет границы ячейки по умолчанию.

<a id="entry-2b2f9fe05b02ea"></a>

### `table_even_row_bg`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет фона по умолчанию для четных строк.

<a id="entry-f8289e8d17ad48"></a>

### `table_odd_row_bg`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет фона по умолчанию для нечетных строк.

<a id="entry-aff899aada1f71"></a>

### `line_separation`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Дополнительный вертикальный интервал между строками (в пикселях), интервал добавляется к спуску строки. Это значение может быть отрицательным.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-e3f0b560ad766f"></a>

### `paragraph_separation`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Дополнительный вертикальный интервал между абзацами (в пикселях). Интервал добавляется после последней строки. Это значение может быть отрицательным.

<a id="entry-fa7b089507cc40"></a>

### `shadow_offset_x`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Горизонтальное смещение тени шрифта.

<a id="entry-98f0f466819d9b"></a>

### `shadow_offset_y`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Вертикальное смещение тени шрифта.

<a id="entry-673653fd3c272e"></a>

### `shadow_outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Размер контура тени.

<a id="entry-c09fdd54c63b21"></a>

### `strikethrough_alpha`

Категория темы `constant` · Тип `int` · По умолчанию `50`

Прозрачность цвета зачеркивания по умолчанию (в процентах). Для зачеркивания с пользовательским цветом этот элемент темы используется только в том случае, если альфа пользовательского цвета равна `0.0` (полностью прозрачный).

<a id="entry-1ab9b049c02790"></a>

### `table_h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `3`

Горизонтальное разделение элементов в таблице.

<a id="entry-64b4e6b241b08b"></a>

### `table_v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `3`

Вертикальное разделение элементов в таблице.

<a id="entry-b5ec0b0a49de62"></a>

### `text_highlight_h_padding`

Категория темы `constant` · Тип `int` · По умолчанию `3`

Горизонтальный отступ вокруг полей, нарисованных тегами `[fgcolor]` и `[bgcolor]`. Это не влияет на внешний вид выделения текста. Чтобы избежать риска перекрытия соседних выделений, установите это значение на `0`, чтобы отключить отступ.

<a id="entry-9346301b2a1ab4"></a>

### `text_highlight_v_padding`

Категория темы `constant` · Тип `int` · По умолчанию `3`

Вертикальный отступ вокруг полей, нарисованных тегами `[fgcolor]` и `[bgcolor]`. Это не влияет на внешний вид выделения текста. Чтобы избежать риска перекрытия соседних выделений, установите это значение на `0`, чтобы отключить отступ.

<a id="entry-da884bc53b83cd"></a>

### `underline_alpha`

Категория темы `constant` · Тип `int` · По умолчанию `50`

Прозрачность цвета подчеркивания по умолчанию (в процентах). Для подчеркиваний с пользовательским цветом этот элемент темы используется только в том случае, если альфа пользовательского цвета равна `0.0` (полностью прозрачный).

<a id="entry-8d393eb957dcbe"></a>

### `bold_font`

Категория темы `font` · Тип `Font`

Шрифт, используемый для жирного текста.

<a id="entry-2eea9f1907a2b6"></a>

### `bold_italics_font`

Категория темы `font` · Тип `Font`

Шрифт, используемый для жирного курсивного текста.

<a id="entry-e16e445ae03f8b"></a>

### `italics_font`

Категория темы `font` · Тип `Font`

Шрифт, используемый для курсивного текста.

<a id="entry-8bdfc001136a10"></a>

### `mono_font`

Категория темы `font` · Тип `Font`

Шрифт, используемый для моноширинного текста.

<a id="entry-525abe655b0003"></a>

### `normal_font`

Категория темы `font` · Тип `Font`

Шрифт текста по умолчанию.

<a id="entry-ffaeaf1e1a9d8d"></a>

### `bold_font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта, используемый для жирного текста.

<a id="entry-9cf8ab7421211b"></a>

### `bold_italics_font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта, используемый для жирного курсивного текста.

<a id="entry-5c136b434c9909"></a>

### `italics_font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта, используемый для курсивного текста.

<a id="entry-bf3fbdfdf2475c"></a>

### `mono_font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта, используемый для моноширинного текста.

<a id="entry-dc0685227e4a22"></a>

### `normal_font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста по умолчанию.

<a id="entry-618016d9ed3079"></a>

### `horizontal_rule`

Категория темы `icon` · Тип `Texture2D`

Текстура горизонтальной линейки.

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

Фон, используемый при фокусировке [RichTextLabel](type-RichTextLabel.md). Фокус `focus` [StyleBox](type-StyleBox.md) отображается *над* базовым [StyleBox](type-StyleBox.md), поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы базовый [StyleBox](type-StyleBox.md) оставался видимым. Для этой цели хорошо подходит [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-d8f4515963973b"></a>

### `normal`

Категория темы `style` · Тип `StyleBox`

Обычный фон для [RichTextLabel](type-RichTextLabel.md).

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Срабатывает, когда документ полностью загружен.
**Примечание:** Это может произойти до того, как текст будет обработан для рисования. Значения прокрутки могут быть недействительны, пока документ не будет отрисован в первый раз после этого сигнала.

<a id="entry-f134c4adb689ee"></a>

### `meta_clicked(meta: Variant)`

Срабатывает, когда пользователь нажимает на содержимое между метатегами (URL). Если мета определена в BBCode, например. [codeskip-lint][Text]({"key": "value"})`, то параметр для этого сигнала всегда будет типа [String](type-String.md). Если требуется определенный тип или объект, необходимо использовать метод `push_meta` для ручной вставки данных в стек тегов. В качестве альтернативы можно преобразовать входные данные [String](type-String.md) в нужный тип на основе их содержимого (например, вызвав `JSON.parse` для него). 
Например, следующий метод можно подключить к `meta_clicked`, чтобы открывать нажатые URL-адреса с помощью веб-браузера пользователя по умолчанию:



```gdscript
# Это предполагает, что сигнал `meta_clicked` RichTextLabel был подключен
# к функции ниже с помощью диалогового окна подключения сигнала.
func _richtextlabel_on_meta_clicked(meta):
	# `meta` имеет тип Variant, поэтому преобразуйте его в String, чтобы избежать ошибок скрипта во время выполнения.
	OS.shell_open(str(meta))
```

<a id="entry-3d00cf853817b8"></a>

### `meta_hover_ended(meta: Variant)`

Срабатывает, когда указатель мыши покидает мета-тег.

<a id="entry-d889af004940a7"></a>

### `meta_hover_started(meta: Variant)`

Срабатывает при попадании мыши на мета-тег.

## Константы и перечисления

<a id="entry-be0e4727b7001e"></a>

### `LIST_NUMBERS`

Значение `0` · Перечисление `ListType`

Каждый элемент списка имеет числовой маркер.

<a id="entry-be9121bc79d800"></a>

### `LIST_LETTERS`

Значение `1` · Перечисление `ListType`

Каждый элемент списка имеет буквенный маркер.

<a id="entry-fc4b225919da31"></a>

### `LIST_ROMAN`

Значение `2` · Перечисление `ListType`

Каждый пункт списка имеет римский номер-маркер.

<a id="entry-60c9cc8746a912"></a>

### `LIST_DOTS`

Значение `3` · Перечисление `ListType`

Каждый элемент списка имеет маркер в виде заполненного круга.

<a id="entry-bb4a7d53cd11ed"></a>

### `MENU_COPY`

Значение `0` · Перечисление `MenuItems`

Копирует выделенный текст.

<a id="entry-bc75bd789e2de6"></a>

### `MENU_SELECT_ALL`

Значение `1` · Перечисление `MenuItems`

Выделяет весь текст [RichTextLabel](type-RichTextLabel.md).

<a id="entry-5a126869ef67fa"></a>

### `MENU_MAX`

Значение `2` · Перечисление `MenuItems`

Представляет размер перечисления `MenuItems`.

<a id="entry-7cb8d7cb332f29"></a>

### `META_UNDERLINE_NEVER`

Значение `0` · Перечисление `MetaUnderline`

Метатег не отображает подчеркивание, даже если `meta_underlined` имеет значение `true`.

<a id="entry-813b8abc92b296"></a>

### `META_UNDERLINE_ALWAYS`

Значение `1` · Перечисление `MetaUnderline`

Если `meta_underlined` имеет значение `true`, метатег всегда отображает подчеркивание.

<a id="entry-440a61b0602313"></a>

### `META_UNDERLINE_ON_HOVER`

Значение `2` · Перечисление `MetaUnderline`

Если `meta_underlined` имеет значение `true`, метатег отображает подчеркивание при наведении на него курсора мыши.

<a id="entry-bc06ab65a8093c"></a>

### `UPDATE_TEXTURE`

Значение `1` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, `update_image` изменяет текстуру изображения.

<a id="entry-06e9e9763d3ea5"></a>

### `UPDATE_SIZE`

Значение `2` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, `update_image` изменяет размер изображения.

<a id="entry-1c424cf2178966"></a>

### `UPDATE_COLOR`

Значение `4` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, `update_image` изменяет цвет изображения.

<a id="entry-0cd58205bbd920"></a>

### `UPDATE_ALIGNMENT`

Значение `8` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, `update_image` изменяет выравнивание изображения по строке.

<a id="entry-ead4ba34b94b2c"></a>

### `UPDATE_REGION`

Значение `16` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, `update_image` изменяет область текстуры изображения.

<a id="entry-948cb78a42ff42"></a>

### `UPDATE_PAD`

Значение `32` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, `update_image` изменяет заполнение изображения.

<a id="entry-e0c9cbe02f9fcd"></a>

### `UPDATE_TOOLTIP`

Значение `64` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, `update_image` изменяет всплывающую подсказку изображения.

<a id="entry-08f4049d4402c7"></a>

### `UPDATE_WIDTH_UNIT`

Значение `128` · Перечисление `ImageUpdateMask` · Битовая маска `true`

Если этот бит установлен, метод `update_image` изменяет единицы измерения, используемые для расчета размера изображения.

<a id="entry-e299f3ac1e0cb0"></a>

### `IMAGE_UNIT_PIXEL`

Значение `0` · Перечисление `ImageUnit`

Изображения, созданные с помощью этого модуля, будут В пикселях.

<a id="entry-91f0b79631e30d"></a>

### `IMAGE_UNIT_PERCENT`

Значение `1` · Перечисление `ImageUnit`

Изображения, нарисованные с использованием этой единицы, будут составлять процент от ширины элемента управления.

<a id="entry-29e6322bc862f8"></a>

### `IMAGE_UNIT_EM`

Значение `2` · Перечисление `ImageUnit`

Изображения, нарисованные с использованием этой единицы, будут составлять процент от размера окружающего шрифта.

## Дополнительные методы в дампе Windows

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[rich_text_label.cpp, строка 7384](../source/scene/7b1a5fbe91ef12.html#f200)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3b097d42b15d7"></a>

### `set_structured_text_bidi_override(parser: enum::TextServer.StructuredTextParser) → void`

[rich_text_label.cpp, строка 7554](../source/scene/7b1a5fbe91ef12.html#f216)

Записывает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bab62e5d82604"></a>

### `get_structured_text_bidi_override() → enum::TextServer.StructuredTextParser`

[rich_text_label.cpp, строка 7570](../source/scene/7b1a5fbe91ef12.html#f217)

Возвращает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d933d56d972e3"></a>

### `set_structured_text_bidi_override_options(args: Array) → void`

[rich_text_label.cpp, строка 7574](../source/scene/7b1a5fbe91ef12.html#f218)

Записывает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1964c909961c3"></a>

### `get_structured_text_bidi_override_options() → Array`

[rich_text_label.cpp, строка 7586](../source/scene/7b1a5fbe91ef12.html#f219)

Возвращает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4055960d08f162"></a>

### `set_text_direction(direction: enum::Control.TextDirection) → void`

[rich_text_label.cpp, строка 7460](../source/scene/7b1a5fbe91ef12.html#f206)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1916ae04c67d1e"></a>

### `get_text_direction() → enum::Control.TextDirection`

[rich_text_label.cpp, строка 7477](../source/scene/7b1a5fbe91ef12.html#f207)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[rich_text_label.cpp, строка 7590](../source/scene/7b1a5fbe91ef12.html#f220)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[rich_text_label.cpp, строка 7606](../source/scene/7b1a5fbe91ef12.html#f221)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fba723827101a5"></a>

### `set_horizontal_alignment(alignment: enum::HorizontalAlignment) → void`

[rich_text_label.cpp, строка 7481](../source/scene/7b1a5fbe91ef12.html#f208)

Записывает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b01f1ffe0f48f"></a>

### `get_horizontal_alignment() → enum::HorizontalAlignment`

[rich_text_label.cpp, строка 7497](../source/scene/7b1a5fbe91ef12.html#f209)

Возвращает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb4aeed2b01838"></a>

### `set_vertical_alignment(alignment: enum::VerticalAlignment) → void`

[rich_text_label.cpp, строка 7501](../source/scene/7b1a5fbe91ef12.html#f210)

Записывает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34fe9fb4fb9e88"></a>

### `get_vertical_alignment() → enum::VerticalAlignment`

[rich_text_label.cpp, строка 7512](../source/scene/7b1a5fbe91ef12.html#f211)

Возвращает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8374b5f4e10111"></a>

### `set_justification_flags(justification_flags: bitfield::TextServer.JustificationFlag) → void`

[rich_text_label.cpp, строка 7516](../source/scene/7b1a5fbe91ef12.html#f212)

Записывает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f5f05c17aee137"></a>

### `get_justification_flags() → bitfield::TextServer.JustificationFlag`

[rich_text_label.cpp, строка 7531](../source/scene/7b1a5fbe91ef12.html#f213)

Возвращает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d2d1487b550c2e"></a>

### `set_tab_stops(tab_stops: PackedFloat32Array) → void`

[rich_text_label.cpp, строка 7535](../source/scene/7b1a5fbe91ef12.html#f214)

Записывает значение свойства `tab_stops`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d8d6cde69a6c94"></a>

### `get_tab_stops() → PackedFloat32Array`

[rich_text_label.cpp, строка 7550](../source/scene/7b1a5fbe91ef12.html#f215)

Возвращает значение свойства `tab_stops`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2438df6398ed0c"></a>

### `set_autowrap_mode(autowrap_mode: enum::TextServer.AutowrapMode) → void`

[rich_text_label.cpp, строка 7610](../source/scene/7b1a5fbe91ef12.html#f222)

Записывает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-077be92a7e589c"></a>

### `get_autowrap_mode() → enum::TextServer.AutowrapMode`

[rich_text_label.cpp, строка 7623](../source/scene/7b1a5fbe91ef12.html#f223)

Возвращает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa2b4aac1a3cf4"></a>

### `set_autowrap_trim_flags(autowrap_trim_flags: bitfield::TextServer.LineBreakFlag) → void`

[rich_text_label.cpp, строка 7627](../source/scene/7b1a5fbe91ef12.html#f224)

Записывает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-188db917ff5e0d"></a>

### `get_autowrap_trim_flags() → bitfield::TextServer.LineBreakFlag`

[rich_text_label.cpp, строка 7639](../source/scene/7b1a5fbe91ef12.html#f225)

Возвращает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0f8f14e3bab356"></a>

### `set_meta_underline(enable: bool) → void`

[rich_text_label.cpp, строка 5375](../source/scene/7b1a5fbe91ef12.html#f148)

Записывает значение свойства `meta_underlined`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad09f7be8b32c8"></a>

### `is_meta_underlined() → bool`

[rich_text_label.cpp, строка 5384](../source/scene/7b1a5fbe91ef12.html#f149)

Возвращает значение свойства `meta_underlined`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dfbb2f71852e16"></a>

### `set_hint_underline(enable: bool) → void`

[rich_text_label.cpp, строка 5388](../source/scene/7b1a5fbe91ef12.html#f150)

Записывает значение свойства `hint_underlined`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cfa1c4b4a1c06e"></a>

### `is_hint_underlined() → bool`

[rich_text_label.cpp, строка 5393](../source/scene/7b1a5fbe91ef12.html#f151)

Возвращает значение свойства `hint_underlined`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-10766d419c52f0"></a>

### `set_scroll_active(active: bool) → void`

[rich_text_label.cpp, строка 5402](../source/scene/7b1a5fbe91ef12.html#f153)

Записывает значение свойства `scroll_active`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-453893120ae427"></a>

### `is_scroll_active() → bool`

[rich_text_label.cpp, строка 5414](../source/scene/7b1a5fbe91ef12.html#f154)

Возвращает значение свойства `scroll_active`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-39467f8ec947a4"></a>

### `set_scroll_follow_visible_characters(follow: bool) → void`

[rich_text_label.cpp, строка 5443](../source/scene/7b1a5fbe91ef12.html#f158)

Записывает значение свойства `scroll_following_visible_characters`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3542fa3bd0312"></a>

### `is_scroll_following_visible_characters() → bool`

[rich_text_label.cpp, строка 5450](../source/scene/7b1a5fbe91ef12.html#f159)

Возвращает значение свойства `scroll_following_visible_characters`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-73b955d3ed4522"></a>

### `set_scroll_follow(follow: bool) → void`

[rich_text_label.cpp, строка 5418](../source/scene/7b1a5fbe91ef12.html#f155)

Записывает значение свойства `scroll_following`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8b37fec33a1ff4"></a>

### `is_scroll_following() → bool`

[rich_text_label.cpp, строка 5425](../source/scene/7b1a5fbe91ef12.html#f156)

Возвращает значение свойства `scroll_following`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf013d4411789e"></a>

### `set_tab_size(spaces: int) → void`

[rich_text_label.cpp, строка 5344](../source/scene/7b1a5fbe91ef12.html#f144)

Записывает значение свойства `tab_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94da31c8b489b1"></a>

### `get_tab_size() → int`

[rich_text_label.cpp, строка 5358](../source/scene/7b1a5fbe91ef12.html#f145)

Возвращает значение свойства `tab_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-14fa589aaddbe6"></a>

### `set_fit_content(enabled: bool) → void`

[rich_text_label.cpp, строка 5362](../source/scene/7b1a5fbe91ef12.html#f146)

Записывает значение свойства `fit_content`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d911f88fda0f71"></a>

### `is_fit_content_enabled() → bool`

[rich_text_label.cpp, строка 5371](../source/scene/7b1a5fbe91ef12.html#f147)

Возвращает значение свойства `fit_content`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb28a1e7a6b51d"></a>

### `set_selection_enabled(enabled: bool) → void`

[rich_text_label.cpp, строка 6902](../source/scene/7b1a5fbe91ef12.html#f175)

Записывает значение свойства `selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bb8215bb655ced"></a>

### `is_selection_enabled() → bool`

[rich_text_label.cpp, строка 7326](../source/scene/7b1a5fbe91ef12.html#f193)

Возвращает значение свойства `selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-196802e1544ed1"></a>

### `set_context_menu_enabled(enabled: bool) → void`

[rich_text_label.cpp, строка 7221](../source/scene/7b1a5fbe91ef12.html#f184)

Записывает значение свойства `context_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ace803c5ad263f"></a>

### `is_context_menu_enabled() → bool`

[rich_text_label.cpp, строка 7225](../source/scene/7b1a5fbe91ef12.html#f185)

Возвращает значение свойства `context_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e65742bb343bcb"></a>

### `set_shortcut_keys_enabled(enabled: bool) → void`

[rich_text_label.cpp, строка 7229](../source/scene/7b1a5fbe91ef12.html#f186)

Записывает значение свойства `shortcut_keys_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92e85eb4d5161b"></a>

### `is_shortcut_keys_enabled() → bool`

[rich_text_label.cpp, строка 7233](../source/scene/7b1a5fbe91ef12.html#f187)

Возвращает значение свойства `shortcut_keys_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b2584e21940c8a"></a>

### `set_deselect_on_focus_loss_enabled(enable: bool) → void`

[rich_text_label.cpp, строка 6919](../source/scene/7b1a5fbe91ef12.html#f176)

Записывает значение свойства `deselect_on_focus_loss_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2121d39fc1a119"></a>

### `is_deselect_on_focus_loss_enabled() → bool`

[rich_text_label.cpp, строка 7330](../source/scene/7b1a5fbe91ef12.html#f194)

Возвращает значение свойства `deselect_on_focus_loss_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4049525e251999"></a>

### `set_drag_and_drop_selection_enabled(enable: bool) → void`

[rich_text_label.cpp, строка 7334](../source/scene/7b1a5fbe91ef12.html#f195)

Записывает значение свойства `drag_and_drop_selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a98a2fda5be5bf"></a>

### `is_drag_and_drop_selection_enabled() → bool`

[rich_text_label.cpp, строка 7338](../source/scene/7b1a5fbe91ef12.html#f196)

Возвращает значение свойства `drag_and_drop_selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[rich_text_label.cpp, строка 7418](../source/scene/7b1a5fbe91ef12.html#f202)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ede5ba62ce247"></a>

### `set_threaded(threaded: bool) → void`

[rich_text_label.cpp, строка 4046](../source/scene/7b1a5fbe91ef12.html#f80)

Записывает значение свойства `threaded`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dd8ab602865e7a"></a>

### `is_threaded() → bool`

[rich_text_label.cpp, строка 4054](../source/scene/7b1a5fbe91ef12.html#f81)

Возвращает значение свойства `threaded`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3ec5e3be84c015"></a>

### `set_progress_bar_delay(delay_ms: int) → void`

[rich_text_label.cpp, строка 4058](../source/scene/7b1a5fbe91ef12.html#f82)

Записывает значение свойства `progress_bar_delay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a6c16221e0f51"></a>

### `get_progress_bar_delay() → int`

[rich_text_label.cpp, строка 4062](../source/scene/7b1a5fbe91ef12.html#f83)

Возвращает значение свойства `progress_bar_delay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-785b8f698b4c98"></a>

### `set_visible_characters(amount: int) → void`

[rich_text_label.cpp, строка 8151](../source/scene/7b1a5fbe91ef12.html#f242)

Записывает значение свойства `visible_characters`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d8f685ff72eb1"></a>

### `get_visible_characters() → int`

[rich_text_label.cpp, строка 8209](../source/scene/7b1a5fbe91ef12.html#f243)

Возвращает значение свойства `visible_characters`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cea5a444238971"></a>

### `get_visible_characters_behavior() → enum::TextServer.VisibleCharactersBehavior`

[rich_text_label.cpp, строка 8135](../source/scene/7b1a5fbe91ef12.html#f240)

Возвращает значение свойства `visible_characters_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6d3f8beb0b6933"></a>

### `set_visible_characters_behavior(behavior: enum::TextServer.VisibleCharactersBehavior) → void`

[rich_text_label.cpp, строка 8139](../source/scene/7b1a5fbe91ef12.html#f241)

Записывает значение свойства `visible_characters_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59d0603555666e"></a>

### `set_visible_ratio(ratio: float) → void`

[rich_text_label.cpp, строка 7643](../source/scene/7b1a5fbe91ef12.html#f226)

Записывает значение свойства `visible_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d100144af649db"></a>

### `get_visible_ratio() → float`

[rich_text_label.cpp, строка 7703](../source/scene/7b1a5fbe91ef12.html#f227)

Возвращает значение свойства `visible_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a76d61d676d0e9"></a>

### `set_use_bbcode(enable: bool) → void`

[rich_text_label.cpp, строка 7422](../source/scene/7b1a5fbe91ef12.html#f203)

Записывает значение свойства `bbcode_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d3256668ab12c7"></a>

### `is_using_bbcode() → bool`

[rich_text_label.cpp, строка 7434](../source/scene/7b1a5fbe91ef12.html#f204)

Возвращает значение свойства `bbcode_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7d477459b280c1"></a>

### `set_effects(effects: Array) → void`

[rich_text_label.cpp, строка 7707](../source/scene/7b1a5fbe91ef12.html#f228)

Записывает значение свойства `custom_effects`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-96270ef48436ff"></a>

### `get_effects() → Array`

[rich_text_label.cpp, строка 7712](../source/scene/7b1a5fbe91ef12.html#f229)

Возвращает значение свойства `custom_effects`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/gui/rich_text_label.compat.inc](../source/scene/a537c423ad6926.html)
- [scene/gui/rich_text_label.cpp](../source/scene/7b1a5fbe91ef12.html)
- [scene/gui/rich_text_label.h](../source/scene/f8687d43a30fbe.html)
