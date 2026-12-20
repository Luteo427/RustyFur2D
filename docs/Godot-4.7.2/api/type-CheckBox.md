# CheckBox

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Button](type-Button.md) → [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CheckBox.xml)

Кнопка, представляющая бинарный выбор.

[CheckBox](type-CheckBox.md) позволяет пользователю выбрать один из двух возможных вариантов. Он похож на [CheckButton](type-CheckButton.md) по функциональности, но имеет другой внешний вид. Чтобы следовать установленным шаблонам UX, рекомендуется использовать [CheckBox](type-CheckBox.md), когда переключение **не** оказывает немедленного эффекта на что-либо. Например, его можно использовать, когда переключение будет выполнять что-либо только после нажатия кнопки подтверждения.
См. также [BaseButton](type-BaseButton.md), который содержит общие свойства и методы, связанные с этим узлом.
Когда `BaseButton.button_group` указывает [ButtonGroup](type-ButtonGroup.md), [CheckBox](type-CheckBox.md) меняет свой внешний вид на вид переключателя и использует различные свойства темы `radio_*`.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_text_alignment` · Чтение `get_text_alignment` · Переопределяет `Button` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Свойство унаследовано от [Button](type-Button.md). Здесь приведено значение для CheckBox.

Правила выравнивания текста кнопки.

<a id="entry-b3b9638efa3408"></a>

### `toggle_mode`

Тип `bool` · Запись `set_toggle_mode` · Чтение `is_toggle_mode` · Переопределяет `BaseButton` · По умолчанию `true`

Свойство унаследовано от [BaseButton](type-BaseButton.md). Здесь приведено значение для CheckBox.

Если `true`, кнопка находится в режиме переключения. Заставляет кнопку переключать состояние между нажатым и ненажатым каждый раз, когда нажимается ее область.

## Элементы темы

<a id="entry-34630c4e907f06"></a>

### `checkbox_checked_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет отмеченного значка при нажатии на флажок.

<a id="entry-56ae68629e4190"></a>

### `checkbox_unchecked_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет неотмеченного значка, когда флажок не нажат.

<a id="entry-94f53e77edb758"></a>

### `check_v_offset`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Вертикальное смещение, используемое при отрисовке значков галочек (в пикселях).

<a id="entry-be9ac534b115c9"></a>

### `checked`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый при установке флажка [CheckBox](type-CheckBox.md).

<a id="entry-9de105980e8c7a"></a>

### `checked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда [CheckBox](type-CheckBox.md) отмечен и отключен.

<a id="entry-96029b98f6e525"></a>

### `radio_checked`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда [CheckBox](type-CheckBox.md) настроен как переключатель и отмечен.

<a id="entry-1c991e72a10cc7"></a>

### `radio_checked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда [CheckBox](type-CheckBox.md) настроен как переключатель, отключен и не отмечен.

<a id="entry-be3c2aa27b268f"></a>

### `radio_unchecked`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда [CheckBox](type-CheckBox.md) настроен как переключатель и не отмечен.

<a id="entry-6707160cd0f8e5"></a>

### `radio_unchecked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда [CheckBox](type-CheckBox.md) настроен как переключатель, отключен и не отмечен.

<a id="entry-ec5a6b9bd25655"></a>

### `unchecked`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда флажок [CheckBox](type-CheckBox.md) не отмечен.

<a id="entry-5d187bc851faa0"></a>

### `unchecked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок галочки, отображаемый, когда флажок [CheckBox](type-CheckBox.md) не отмечен и отключен.

## Реализация в исходниках

- [scene/gui/check_box.cpp](../source/scene/2ff82874b2ace7.html)
