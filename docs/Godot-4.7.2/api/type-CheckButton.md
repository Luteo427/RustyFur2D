# CheckButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Button](type-Button.md) → [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CheckButton.xml)

Кнопка, представляющая бинарный выбор.

[CheckButton](type-CheckButton.md) — это кнопка-переключатель, отображаемая как поле для флажка. По функциональности она похожа на [CheckBox](type-CheckBox.md), но имеет другой внешний вид. Чтобы следовать установленным шаблонам UX, рекомендуется использовать [CheckButton](type-CheckButton.md), когда переключение оказывает **немедленный** эффект на что-либо. Например, ее можно использовать, когда нажатие показывает или скрывает расширенные настройки, не запрашивая у пользователя подтверждения этого действия.
См. также [BaseButton](type-BaseButton.md), который содержит общие свойства и методы, связанные с этим узлом.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_text_alignment` · Чтение `get_text_alignment` · Переопределяет `Button` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Свойство унаследовано от [Button](type-Button.md). Здесь приведено значение для CheckButton.

Правила выравнивания текста кнопки.

<a id="entry-b3b9638efa3408"></a>

### `toggle_mode`

Тип `bool` · Запись `set_toggle_mode` · Чтение `is_toggle_mode` · Переопределяет `BaseButton` · По умолчанию `true`

Свойство унаследовано от [BaseButton](type-BaseButton.md). Здесь приведено значение для CheckButton.

Если `true`, кнопка находится в режиме переключения. Заставляет кнопку переключать состояние между нажатым и ненажатым каждый раз, когда нажимается ее область.

## Элементы темы

<a id="entry-59c47a71187b22"></a>

### `button_checked_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет отмеченного значка при нажатии на флажок.

<a id="entry-90a749919181b2"></a>

### `button_unchecked_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет неотмеченного значка, когда флажок не нажат.

<a id="entry-94f53e77edb758"></a>

### `check_v_offset`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Вертикальное смещение, используемое при отрисовке значков переключения (в пикселях).

<a id="entry-be9ac534b115c9"></a>

### `checked`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый при установке флажка [CheckButton](type-CheckButton.md) (для макетов слева направо).

<a id="entry-9de105980e8c7a"></a>

### `checked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый, когда [CheckButton](type-CheckButton.md) отмечен и отключен (для макетов слева направо).

<a id="entry-a6d97972268d95"></a>

### `checked_disabled_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый, когда [CheckButton](type-CheckButton.md) отмечен и отключен (для макетов с письмом справа налево).

<a id="entry-63c998aaa70790"></a>

### `checked_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый при установке флажка [CheckButton](type-CheckButton.md) (для макетов с письмом справа налево).

<a id="entry-ec5a6b9bd25655"></a>

### `unchecked`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый при снятом флажке [CheckButton](type-CheckButton.md) (для макетов слева направо).

<a id="entry-5d187bc851faa0"></a>

### `unchecked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый, когда [CheckButton](type-CheckButton.md) не отмечен и отключен (для макетов слева направо).

<a id="entry-67bc63032c90ff"></a>

### `unchecked_disabled_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый, когда [CheckButton](type-CheckButton.md) не отмечен и отключен (для макетов с письмом справа налево).

<a id="entry-12db8dc8e9b1b6"></a>

### `unchecked_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок, отображаемый при снятом флажке [CheckButton](type-CheckButton.md) (для макетов с письмом справа налево).

## Реализация в исходниках

- [scene/gui/check_button.cpp](../source/scene/50c44657c6b651.html)
