# Button

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Button.xml)

Тематическая кнопка, которая может содержать текст и значок.

[Button](type-Button.md) — это стандартная кнопка с поддержкой тем. Она может содержать текст и иконку, которые будут отображаться в соответствии с текущей [Theme](type-Theme.md).
**Пример:** Создайте кнопку и подключите к ней метод, который будет вызываться при нажатии кнопки:



```gdscript
func _ready():
	var button = Button.new()
	button.text = "Нажмите сюда"
	button.pressed.connect(_button_pressed)
	add_child(button)

func _button_pressed():
	print("Привет, мир!")
```




```csharp
public override void _Ready()
{
	var button = new Button();
	button.Text = "Нажмите сюда";
	button.Pressed += ButtonPressed;
	AddChild(button);
}

private void ButtonPressed()
{
	GD.Print("Привет, мир!");
}
```



См. также [BaseButton](type-BaseButton.md), содержащий общие свойства и методы, связанные с этим узлом.
**Примечание:** Кнопки поддерживают мультитач с помощью сенсорного ввода, позволяя нажимать несколько кнопок одновременно. В противном случае используется ввод с мыши, ограничивая взаимодействие одним нажатием кнопки за раз.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)
- [Operating System Testing Demo](https://godotengine.org/asset-library/asset/2789)

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_text_alignment` · Чтение `get_text_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `1`

Правила выравнивания текста кнопки.

<a id="entry-0cf5b539fb4199"></a>

### `autowrap_mode`

Тип `int` · Запись `set_autowrap_mode` · Чтение `get_autowrap_mode` · Перечисление `TextServer.AutowrapMode` · По умолчанию `0`

Если задано значение, отличное от `TextServer.AUTOWRAP_OFF`, текст будет заключен внутри ограничивающего прямоугольника узла.

<a id="entry-ab9339285c0ddd"></a>

### `autowrap_trim_flags`

Тип `int` · Запись `set_autowrap_trim_flags` · Чтение `get_autowrap_trim_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true` · По умолчанию `128`

Флаги обрезки пространства автопереноса. См. `TextServer.BREAK_TRIM_START_EDGE_SPACES` и `TextServer.BREAK_TRIM_END_EDGE_SPACES` для получения дополнительной информации.

<a id="entry-3532a2c3a59806"></a>

### `clip_text`

Тип `bool` · Запись `set_clip_text` · Чтение `get_clip_text` · По умолчанию `false`

Если `true`, текст, который слишком велик для кнопки, обрезается по горизонтали. Если `false`, кнопка всегда будет достаточно широкой, чтобы вместить текст. Текст не обрезается по вертикали, и высота кнопки не зависит от этого свойства.

<a id="entry-2357727842a9f3"></a>

### `expand_icon`

Тип `bool` · Запись `set_expand_icon` · Чтение `is_expand_icon` · По умолчанию `false`

При включении значок кнопки будет расширяться/уменьшаться, чтобы соответствовать размеру кнопки, сохраняя при этом ее аспект. См. также `icon_max_width`.

<a id="entry-e3cf2743fa2bc3"></a>

### `flat`

Тип `bool` · Запись `set_flat` · Чтение `is_flat` · По умолчанию `false`

На плоских кнопках не отображается оформление.

<a id="entry-f8b00582578585"></a>

### `icon`

Тип `Texture2D` · Запись `set_button_icon` · Чтение `get_button_icon`

Значок кнопки, если текст присутствует, значок будет помещен перед текстом.
Чтобы изменить поле и интервал значка, используйте свойство темы `h_separation` и свойства `content_margin_*` используемых [StyleBox](type-StyleBox.md)es.

<a id="entry-54765ea21b421f"></a>

### `icon_alignment`

Тип `int` · Запись `set_icon_alignment` · Чтение `get_icon_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Указывает, должен ли значок быть выровнен горизонтально по левому, правому или центру кнопки. Использует те же константы `HorizontalAlignment`, что и выравнивание текста. Если центрировать по горизонтали и вертикали, текст будет отрисован поверх значка.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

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

<a id="entry-5238fe500d59a8"></a>

### `vertical_icon_alignment`

Тип `int` · Запись `set_vertical_icon_alignment` · Чтение `get_vertical_icon_alignment` · Перечисление `VerticalAlignment` · По умолчанию `1`

Указывает, должен ли значок быть выровнен вертикально по верху, низу или центру кнопки. Использует те же константы `VerticalAlignment`, что и выравнивание текста. Если центрировать по горизонтали и вертикали, текст будет отрисован поверх значка.

## Элементы темы

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Текст по умолчанию [Color](type-Color.md) [Button](type-Button.md).

<a id="entry-376ca23ecf43dc"></a>

### `font_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

Текст [Color](type-Color.md) используется, когда [Button](type-Button.md) отключена.

<a id="entry-14d0198a2a2b73"></a>

### `font_focus_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Текст [Color](type-Color.md), используемый, когда [Button](type-Button.md) находится в фокусе. Заменяет только обычный цвет текста кнопки. Отключенные, наведенные и нажатые состояния имеют приоритет над этим цветом.

<a id="entry-a59f2d3a0f8fa1"></a>

### `font_hover_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Текст [Color](type-Color.md), используемый при наведении курсора на [Button](type-Button.md).

<a id="entry-fb349ae6a9c799"></a>

### `font_hover_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при наведении и нажатии [Button](type-Button.md).

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста [Button](type-Button.md).

<a id="entry-feb8954be3ab94"></a>

### `font_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Текст [Цвет], используемый при нажатии [Кнопки].

<a id="entry-f6e98f194aed67"></a>

### `icon_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.4)`

Значок модуляции [Цвета] используется, когда [Кнопка] отключена.

<a id="entry-1b7b9b502221aa"></a>

### `icon_focus_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Значок modulate [Color](type-Color.md) используется, когда [Button](type-Button.md) находится в фокусе. Заменяет только обычный цвет modulate кнопки. Отключенные, наведенные и нажатые состояния имеют приоритет над этим цветом.

<a id="entry-2bd067cd6f4a81"></a>

### `icon_hover_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Значок модуляции [Color](type-Color.md), используемый при наведении курсора на [Button](type-Button.md).

<a id="entry-d7a97ed9a989a1"></a>

### `icon_hover_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Значок модуляции [Color](type-Color.md), используемый при наведении и нажатии [Button](type-Button.md).

<a id="entry-94b83cab153296"></a>

### `icon_normal_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Значок по умолчанию модулирует [Color](type-Color.md) [Button](type-Button.md).

<a id="entry-81380d9c8e51b3"></a>

### `icon_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Модуляция иконки [Color](type-Color.md), используемый при нажатии [Button](type-Button.md).

<a id="entry-6ff434c718e348"></a>

### `align_to_largest_stylebox`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Эта константа действует как логическое значение. Если `true`, минимальный размер кнопки и выравнивание текста/значка всегда основаны на самых больших полях stylebox, в противном случае они основаны на полях stylebox текущего состояния кнопки.

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное пространство между значком [Button](type-Button.md) и текстом. Отрицательные значения будут рассматриваться как `0` при использовании.

<a id="entry-d1083dd6a8371f"></a>

### `icon_max_width`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Максимально допустимая ширина значка [Button](type-Button.md). Это ограничение применяется поверх размера значка по умолчанию или его расширенного размера, если `expand_icon` равно `true`. Высота регулируется в соответствии с соотношением значка. Если у кнопки есть дополнительные значки (например, [CheckBox](type-CheckBox.md)), они также будут ограничены.

<a id="entry-c6bf9397faa944"></a>

### `line_spacing`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Дополнительный вертикальный интервал между строками (в пикселях), интервал добавляется к спуску строки. Это значение может быть отрицательным.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md) текста [Button](type-Button.md).

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста [Button](type-Button.md).

<a id="entry-5036db8c421608"></a>

### `icon`

Категория темы `icon` · Тип `Texture2D`

Значок по умолчанию для [Button](type-Button.md). Появляется только если `icon` не назначен.

<a id="entry-ad59620ce94dc1"></a>

### `disabled`

Категория темы `style` · Тип `StyleBox` · keywords `enabled`

[StyleBox](type-StyleBox.md) используется, когда [Button](type-Button.md) отключена.

<a id="entry-1729ec0340db69"></a>

### `disabled_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда [Button](type-Button.md) отключена (для макетов текста справа налево).

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда [Button](type-Button.md) находится в фокусе. [Theme_item focus] [StyleBox](type-StyleBox.md) отображается *над* базовым [StyleBox](type-StyleBox.md), поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы базовый [StyleBox](type-StyleBox.md) оставался видимым. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-dc943f7427520e"></a>

### `hover`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при наведении курсора на [Button](type-Button.md).

<a id="entry-225579ae5b3cfb"></a>

### `hover_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при наведении курсора на [Button](type-Button.md) (для макетов с направлением справа налево).

<a id="entry-340170e714e026"></a>

### `hover_pressed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда [Button](type-Button.md) нажата и одновременно находится под курсором.

<a id="entry-d587a6c0d9cfeb"></a>

### `hover_pressed_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при одновременном нажатии и наведении курсора на [Кнопка] (для макетов с направлением справа налево).

<a id="entry-d8f4515963973b"></a>

### `normal`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) по умолчанию для [Кнопки].

<a id="entry-1db19a94b75bb1"></a>

### `normal_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) по умолчанию для [Button](type-Button.md) (для макетов справа налево).

<a id="entry-a1c1483feea6c7"></a>

### `pressed`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при нажатии [Button](type-Button.md).

<a id="entry-eb0a9c6ad218f0"></a>

### `pressed_mirrored`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется при нажатии [Button](type-Button.md) (для макетов с направлением справа налево).

## Дополнительные методы в дампе Windows

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[button.cpp, строка 600](../source/scene/d65c98e3ddb0e4.html#f14)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[button.cpp, строка 615](../source/scene/d65c98e3ddb0e4.html#f15)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-580b2ea613181d"></a>

### `set_text_overrun_behavior(overrun_behavior: enum::TextServer.OverrunBehavior) → void`

[button.cpp, строка 582](../source/scene/d65c98e3ddb0e4.html#f12)

Записывает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4967d8c85ff72b"></a>

### `get_text_overrun_behavior() → enum::TextServer.OverrunBehavior`

[button.cpp, строка 596](../source/scene/d65c98e3ddb0e4.html#f13)

Возвращает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2438df6398ed0c"></a>

### `set_autowrap_mode(autowrap_mode: enum::TextServer.AutowrapMode) → void`

[button.cpp, строка 619](../source/scene/d65c98e3ddb0e4.html#f16)

Записывает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-077be92a7e589c"></a>

### `get_autowrap_mode() → enum::TextServer.AutowrapMode`

[button.cpp, строка 628](../source/scene/d65c98e3ddb0e4.html#f17)

Возвращает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa2b4aac1a3cf4"></a>

### `set_autowrap_trim_flags(autowrap_trim_flags: bitfield::TextServer.LineBreakFlag) → void`

[button.cpp, строка 632](../source/scene/d65c98e3ddb0e4.html#f18)

Записывает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-188db917ff5e0d"></a>

### `get_autowrap_trim_flags() → bitfield::TextServer.LineBreakFlag`

[button.cpp, строка 641](../source/scene/d65c98e3ddb0e4.html#f19)

Возвращает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4055960d08f162"></a>

### `set_text_direction(direction: enum::Control.TextDirection) → void`

[button.cpp, строка 645](../source/scene/d65c98e3ddb0e4.html#f20)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1916ae04c67d1e"></a>

### `get_text_direction() → enum::Control.TextDirection`

[button.cpp, строка 655](../source/scene/d65c98e3ddb0e4.html#f21)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[button.cpp, строка 659](../source/scene/d65c98e3ddb0e4.html#f22)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[button.cpp, строка 668](../source/scene/d65c98e3ddb0e4.html#f23)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ca419053fd7302"></a>

### `set_button_icon(texture: Texture2D) → void`

[button.cpp, строка 672](../source/scene/d65c98e3ddb0e4.html#f24)

Записывает значение свойства `icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5133c0c7f9ffd6"></a>

### `get_button_icon() → Texture2D`

[button.cpp, строка 704](../source/scene/d65c98e3ddb0e4.html#f27)

Возвращает значение свойства `icon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e43501b2db0e13"></a>

### `set_flat(enabled: bool) → void`

[button.cpp, строка 721](../source/scene/d65c98e3ddb0e4.html#f30)

Записывает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b85ad620d2f049"></a>

### `is_flat() → bool`

[button.cpp, строка 728](../source/scene/d65c98e3ddb0e4.html#f31)

Возвращает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6dd457828934a8"></a>

### `set_clip_text(enabled: bool) → void`

[button.cpp, строка 732](../source/scene/d65c98e3ddb0e4.html#f32)

Записывает значение свойства `clip_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e5a013cd42582"></a>

### `get_clip_text() → bool`

[button.cpp, строка 742](../source/scene/d65c98e3ddb0e4.html#f33)

Возвращает значение свойства `clip_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-060f386d6f8013"></a>

### `set_text_alignment(alignment: enum::HorizontalAlignment) → void`

[button.cpp, строка 746](../source/scene/d65c98e3ddb0e4.html#f34)

Записывает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-02aeffa6933bbf"></a>

### `get_text_alignment() → enum::HorizontalAlignment`

[button.cpp, строка 754](../source/scene/d65c98e3ddb0e4.html#f35)

Возвращает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f2111a1264e870"></a>

### `set_icon_alignment(icon_alignment: enum::HorizontalAlignment) → void`

[button.cpp, строка 758](../source/scene/d65c98e3ddb0e4.html#f36)

Записывает значение свойства `icon_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0883b269697968"></a>

### `get_icon_alignment() → enum::HorizontalAlignment`

[button.cpp, строка 782](../source/scene/d65c98e3ddb0e4.html#f38)

Возвращает значение свойства `icon_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4bfcc2a27926af"></a>

### `set_vertical_icon_alignment(vertical_icon_alignment: enum::VerticalAlignment) → void`

[button.cpp, строка 768](../source/scene/d65c98e3ddb0e4.html#f37)

Записывает значение свойства `vertical_icon_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-793eaedd8ab12a"></a>

### `get_vertical_icon_alignment() → enum::VerticalAlignment`

[button.cpp, строка 786](../source/scene/d65c98e3ddb0e4.html#f39)

Возвращает значение свойства `vertical_icon_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0daa67abbe6059"></a>

### `set_expand_icon(enabled: bool) → void`

[button.cpp, строка 708](../source/scene/d65c98e3ddb0e4.html#f28)

Записывает значение свойства `expand_icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f163d02f3af07f"></a>

### `is_expand_icon() → bool`

[button.cpp, строка 717](../source/scene/d65c98e3ddb0e4.html#f29)

Возвращает значение свойства `expand_icon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/button.cpp](../source/scene/d65c98e3ddb0e4.html)
