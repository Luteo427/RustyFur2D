# TextureButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextureButton.xml)

Кнопка на основе текстуры. Поддерживает состояния «Нажато», «Наведено», «Отключено» и «Сфокусировано».

[TextureButton](type-TextureButton.md) имеет ту же функциональность, что и [Button](type-Button.md), за исключением того, что он использует спрайты вместо ресурса Godot [Theme](type-Theme.md). Он быстрее в создании, но не поддерживает локализацию, как более сложные [Control](type-Control.md).
См. также [BaseButton](type-BaseButton.md), который содержит общие свойства и методы, связанные с этим узлом.
**Примечание:** Рекомендуется установить текстуру для «нормального» состояния (`texture_normal`). Если `texture_normal` не задано, [TextureButton](type-TextureButton.md) по-прежнему будет получать входные события и будет доступен для нажатия, но пользователь не сможет увидеть его, пока не активирует другое из его состояний с назначенной текстурой (например, наведет на него курсор, чтобы отобразить `texture_hover`).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Свойства

<a id="entry-4fde308805f181"></a>

### `flip_h`

Тип `bool` · Запись `set_flip_h` · Чтение `is_flipped_h` · По умолчанию `false`

Если `true`, текстура отражена по горизонтали.

<a id="entry-a855dc2fbbee54"></a>

### `flip_v`

Тип `bool` · Запись `set_flip_v` · Чтение `is_flipped_v` · По умолчанию `false`

Если `true`, текстура отражена по вертикали.

<a id="entry-2447ca6ec28a9d"></a>

### `ignore_texture_size`

Тип `bool` · Запись `set_ignore_texture_size` · Чтение `get_ignore_texture_size` · По умолчанию `false`

Если `true`, размер текстуры не будет учитываться при расчете минимального размера, поэтому [TextureButton](type-TextureButton.md) можно уменьшить до размера, превышающего размер текстуры.

<a id="entry-6a3927a271fd06"></a>

### `stretch_mode`

Тип `int` · Запись `set_stretch_mode` · Чтение `get_stretch_mode` · Перечисление `TextureButton.StretchMode` · По умолчанию `2`

Управляет поведением текстуры при изменении размера ограничивающего прямоугольника узла. См. константы `StretchMode` для доступных опций.

<a id="entry-ff1da14c0509e1"></a>

### `texture_click_mask`

Тип `BitMap` · Запись `set_click_mask` · Чтение `get_click_mask`

Черно-белое изображение [BitMap](type-BitMap.md) для использования при обнаружении щелчка. На маске белые пиксели представляют собой область щелчка кнопки. Используйте ее для создания кнопок с изогнутыми формами.

<a id="entry-ad932dbdf3fa51"></a>

### `texture_disabled`

Тип `Texture2D` · Запись `set_texture_disabled` · Чтение `get_texture_disabled`

Текстура для отображения, когда узел отключен. См. `BaseButton.disabled`. Если не назначено, [TextureButton](type-TextureButton.md) отображает `texture_normal` вместо этого.

<a id="entry-60474c88d037a9"></a>

### `texture_focused`

Тип `Texture2D` · Запись `set_texture_focused` · Чтение `get_texture_focused`

Текстура для *наложения на базовую текстуру*, когда узел имеет фокус мыши или клавиатуры. Поскольку `texture_focused` отображается поверх базовой текстуры, следует использовать частично прозрачную текстуру, чтобы гарантировать, что базовая текстура останется видимой. Текстура, представляющая контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте полностью прозрачную текстуру любого размера. Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-e939e5a6e02bea"></a>

### `texture_hover`

Тип `Texture2D` · Запись `set_texture_hover` · Чтение `get_texture_hover`

Текстура, которая будет отображаться при наведении мыши на узел. Если не назначено, [TextureButton](type-TextureButton.md) отображает `texture_normal` вместо этого при наведении.

<a id="entry-8e3cad729d2609"></a>

### `texture_normal`

Тип `Texture2D` · Запись `set_texture_normal` · Чтение `get_texture_normal`

Текстура для отображения по умолчанию, когда узел **не** в отключенном, наведенном или нажатом состоянии. Эта текстура по-прежнему отображается в сфокусированном состоянии, с `texture_focused` нарисованным сверху.

<a id="entry-fa2462e6a8462a"></a>

### `texture_pressed`

Тип `Texture2D` · Запись `set_texture_pressed` · Чтение `get_texture_pressed`

Текстура, которая будет отображаться при наведении мыши на узел, если узел имеет фокус клавиатуры и игрок нажимает клавишу Enter или если игрок нажимает клавишу `BaseButton.shortcut`. Если не назначено, [TextureButton](type-TextureButton.md) отображает `texture_hover` вместо этого при нажатии.

## Константы и перечисления

<a id="entry-b0041a6e273670"></a>

### `STRETCH_SCALE`

Значение `0` · Перечисление `StretchMode`

Масштабируйте так, чтобы он соответствовал ограничивающему прямоугольнику узла.

<a id="entry-fc8c51cffd786e"></a>

### `STRETCH_TILE`

Значение `1` · Перечисление `StretchMode`

Размещает в виде плиток, внутри ограничивающего прямоугольника узла.

<a id="entry-e2a4c0b4ad3c17"></a>

### `STRETCH_KEEP`

Значение `2` · Перечисление `StretchMode`

Текстура сохраняет свой исходный размер и располагается в верхнем левом углу ограничивающего прямоугольника.

<a id="entry-4e88c05c8c7ca9"></a>

### `STRETCH_KEEP_CENTERED`

Значение `3` · Перечисление `StretchMode`

Текстура сохраняет свой исходный размер и остается в центре ограничивающего прямоугольника узла.

<a id="entry-bde1271c92fb8c"></a>

### `STRETCH_KEEP_ASPECT`

Значение `4` · Перечисление `StretchMode`

Масштабируйте текстуру так, чтобы она вписывалась в ограничивающий прямоугольник узла, но сохраняйте пропорции текстуры.

<a id="entry-8c442776787545"></a>

### `STRETCH_KEEP_ASPECT_CENTERED`

Значение `5` · Перечисление `StretchMode`

Масштабируйте текстуру так, чтобы она вписывалась в ограничивающий прямоугольник узла, отцентрируйте ее и сохраните пропорции.

<a id="entry-b736e02bea6711"></a>

### `STRETCH_KEEP_ASPECT_COVERED`

Значение `6` · Перечисление `StretchMode`

Масштабируйте текстуру так, чтобы короткая сторона соответствовала ограничивающему прямоугольнику. Другая сторона обрезалась до границ узла.

## Дополнительные методы в дампе Windows

<a id="entry-4f4f0d7f841ade"></a>

### `set_texture_normal(texture: Texture2D) → void`

[texture_button.cpp, строка 292](../source/scene/d9ffa969dbdaba.html#f4)

Записывает значение свойства `texture_normal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9950b973724e2f"></a>

### `set_texture_pressed(texture: Texture2D) → void`

[texture_button.cpp, строка 296](../source/scene/d9ffa969dbdaba.html#f5)

Записывает значение свойства `texture_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e9d634d8f3688"></a>

### `set_texture_hover(texture: Texture2D) → void`

[texture_button.cpp, строка 300](../source/scene/d9ffa969dbdaba.html#f6)

Записывает значение свойства `texture_hover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4d5d606a6217c"></a>

### `set_texture_disabled(texture: Texture2D) → void`

[texture_button.cpp, строка 304](../source/scene/d9ffa969dbdaba.html#f7)

Записывает значение свойства `texture_disabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-be3aa522f07805"></a>

### `set_texture_focused(texture: Texture2D) → void`

[texture_button.cpp, строка 340](../source/scene/d9ffa969dbdaba.html#f15)

Записывает значение свойства `texture_focused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e7c04ac2c86203"></a>

### `set_click_mask(mask: BitMap) → void`

[texture_button.cpp, строка 308](../source/scene/d9ffa969dbdaba.html#f8)

Записывает значение свойства `texture_click_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-431c7f0c64510f"></a>

### `set_ignore_texture_size(ignore: bool) → void`

[texture_button.cpp, строка 370](../source/scene/d9ffa969dbdaba.html#f19)

Записывает значение свойства `ignore_texture_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7f3b5391bf0a0"></a>

### `set_stretch_mode(mode: enum::TextureButton.StretchMode) → void`

[texture_button.cpp, строка 380](../source/scene/d9ffa969dbdaba.html#f20)

Записывает значение свойства `stretch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1b473e81e503b2"></a>

### `set_flip_h(enable: bool) → void`

[texture_button.cpp, строка 393](../source/scene/d9ffa969dbdaba.html#f22)

Записывает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e68b67aa4383b3"></a>

### `is_flipped_h() → bool`

[texture_button.cpp, строка 402](../source/scene/d9ffa969dbdaba.html#f23)

Возвращает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2fa91b505a4877"></a>

### `set_flip_v(enable: bool) → void`

[texture_button.cpp, строка 406](../source/scene/d9ffa969dbdaba.html#f24)

Записывает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b9f960b91cb68"></a>

### `is_flipped_v() → bool`

[texture_button.cpp, строка 415](../source/scene/d9ffa969dbdaba.html#f25)

Возвращает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b4663d8968ebd2"></a>

### `get_texture_normal() → Texture2D`

[texture_button.cpp, строка 316](../source/scene/d9ffa969dbdaba.html#f9)

Возвращает значение свойства `texture_normal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fe0bdd2f482727"></a>

### `get_texture_pressed() → Texture2D`

[texture_button.cpp, строка 320](../source/scene/d9ffa969dbdaba.html#f10)

Возвращает значение свойства `texture_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d82dc47e3cade6"></a>

### `get_texture_hover() → Texture2D`

[texture_button.cpp, строка 324](../source/scene/d9ffa969dbdaba.html#f11)

Возвращает значение свойства `texture_hover`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-067c50eccc191b"></a>

### `get_texture_disabled() → Texture2D`

[texture_button.cpp, строка 328](../source/scene/d9ffa969dbdaba.html#f12)

Возвращает значение свойства `texture_disabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-34a3604e514b0e"></a>

### `get_texture_focused() → Texture2D`

[texture_button.cpp, строка 336](../source/scene/d9ffa969dbdaba.html#f14)

Возвращает значение свойства `texture_focused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ebff616a88b50a"></a>

### `get_click_mask() → BitMap`

[texture_button.cpp, строка 332](../source/scene/d9ffa969dbdaba.html#f13)

Возвращает значение свойства `texture_click_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-292ee0de62aa1a"></a>

### `get_ignore_texture_size() → bool`

[texture_button.cpp, строка 366](../source/scene/d9ffa969dbdaba.html#f18)

Возвращает значение свойства `ignore_texture_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1f22a8f396e262"></a>

### `get_stretch_mode() → enum::TextureButton.StretchMode`

[texture_button.cpp, строка 389](../source/scene/d9ffa969dbdaba.html#f21)

Возвращает значение свойства `stretch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/texture_button.cpp](../source/scene/d9ffa969dbdaba.html)
