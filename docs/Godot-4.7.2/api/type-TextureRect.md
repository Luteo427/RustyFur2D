# TextureRect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextureRect.xml)

Элемент управления, отображающий текстуру.

Control, отображающий текстуру (например, иконку в графическом интерфейсе). Размещение текстуры контролируется свойством `stretch_mode`. Текстура может масштабироваться, повторяться (тайлиться) или оставаться в центре ограничивающего прямоугольника.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Свойства

<a id="entry-ceaddc07842098"></a>

### `expand_mode`

Тип `int` · Запись `set_expand_mode` · Чтение `get_expand_mode` · Перечисление `TextureRect.ExpandMode` · По умолчанию `0`

Определяет, как определяется минимальный размер на основе размера текстуры.

**experimental** Использование `EXPAND_FIT_WIDTH`, `EXPAND_FIT_WIDTH_PROPORTIONAL`, `EXPAND_FIT_HEIGHT` или `EXPAND_FIT_HEIGHT_PROPORTIONAL` может привести к нестабильному поведению в некоторых элементах управления [Container](type-Container.md). Это поведение может быть переоценено и изменено в будущем.

<a id="entry-4fde308805f181"></a>

### `flip_h`

Тип `bool` · Запись `set_flip_h` · Чтение `is_flipped_h` · По умолчанию `false`

Если `true`, текстура отражена по горизонтали.

<a id="entry-a855dc2fbbee54"></a>

### `flip_v`

Тип `bool` · Запись `set_flip_v` · Чтение `is_flipped_v` · По умолчанию `false`

Если `true`, текстура отражена по вертикали.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для TextureRect.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-6a3927a271fd06"></a>

### `stretch_mode`

Тип `int` · Запись `set_stretch_mode` · Чтение `get_stretch_mode` · Перечисление `TextureRect.StretchMode` · По умолчанию `0`

Управляет поведением текстуры при изменении размера ограничивающего прямоугольника узла.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Ресурс узла [Texture2D](type-Texture2D.md).

## Константы и перечисления

<a id="entry-0d91cb5ba5f4c8"></a>

### `EXPAND_KEEP_SIZE`

Значение `0` · Перечисление `ExpandMode`

Минимальный размер будет равен размеру текстуры, т.е. [TextureRect](type-TextureRect.md) не может быть меньше текстуры.

<a id="entry-d5d31f76f5bcfc"></a>

### `EXPAND_IGNORE_SIZE`

Значение `1` · Перечисление `ExpandMode`

Размер текстуры не будет учитываться при расчете минимального размера, поэтому [TextureRect](type-TextureRect.md) можно уменьшить до размера, превышающего размер текстуры.

<a id="entry-b2042a4308310a"></a>

### `EXPAND_FIT_WIDTH`

Значение `2` · Перечисление `ExpandMode`

Высота текстуры будет проигнорирована. Минимальная ширина будет равна текущей высоте. Полезно для горизонтальных макетов, например, внутри [HBoxContainer](type-HBoxContainer.md).

<a id="entry-27501c8dacc9aa"></a>

### `EXPAND_FIT_WIDTH_PROPORTIONAL`

Значение `3` · Перечисление `ExpandMode`

То же, что и `EXPAND_FIT_WIDTH`, но сохраняет пропорции текстуры.

<a id="entry-1386a44131773d"></a>

### `EXPAND_FIT_HEIGHT`

Значение `4` · Перечисление `ExpandMode`

Ширина текстуры будет проигнорирована. Минимальная высота будет равна текущей ширине. Полезно для вертикальных макетов, например, внутри [VBoxContainer](type-VBoxContainer.md).

<a id="entry-6a0318523c12cb"></a>

### `EXPAND_FIT_HEIGHT_PROPORTIONAL`

Значение `5` · Перечисление `ExpandMode`

То же, что и `EXPAND_FIT_HEIGHT`, но сохраняет пропорции текстуры.

<a id="entry-b0041a6e273670"></a>

### `STRETCH_SCALE`

Значение `0` · Перечисление `StretchMode`

Масштабируйте так, чтобы он соответствовал ограничивающему прямоугольнику узла.

<a id="entry-fc8c51cffd786e"></a>

### `STRETCH_TILE`

Значение `1` · Перечисление `StretchMode`

Замостить внутри ограничивающего прямоугольника узла.
**Примечание:** Режим `STRETCH_TILE` не поддерживается для `texture`, установленного на [AtlasTexture](type-AtlasTexture.md) с ненулевым `AtlasTexture.margin`.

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

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[texture_rect.cpp, строка 223](../source/scene/ebae570de11b3d.html#f6)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[texture_rect.cpp, строка 241](../source/scene/ebae570de11b3d.html#f7)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a8623a681e9a0f"></a>

### `set_expand_mode(expand_mode: enum::TextureRect.ExpandMode) → void`

[texture_rect.cpp, строка 245](../source/scene/ebae570de11b3d.html#f8)

Записывает значение свойства `expand_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-82eeb3eb58d745"></a>

### `get_expand_mode() → enum::TextureRect.ExpandMode`

[texture_rect.cpp, строка 255](../source/scene/ebae570de11b3d.html#f9)

Возвращает значение свойства `expand_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1b473e81e503b2"></a>

### `set_flip_h(enable: bool) → void`

[texture_rect.cpp, строка 273](../source/scene/ebae570de11b3d.html#f12)

Записывает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e68b67aa4383b3"></a>

### `is_flipped_h() → bool`

[texture_rect.cpp, строка 282](../source/scene/ebae570de11b3d.html#f13)

Возвращает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2fa91b505a4877"></a>

### `set_flip_v(enable: bool) → void`

[texture_rect.cpp, строка 286](../source/scene/ebae570de11b3d.html#f14)

Записывает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b9f960b91cb68"></a>

### `is_flipped_v() → bool`

[texture_rect.cpp, строка 295](../source/scene/ebae570de11b3d.html#f15)

Возвращает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5a91e41a0ab95c"></a>

### `set_stretch_mode(stretch_mode: enum::TextureRect.StretchMode) → void`

[texture_rect.cpp, строка 259](../source/scene/ebae570de11b3d.html#f10)

Записывает значение свойства `stretch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-74d877fc043ec9"></a>

### `get_stretch_mode() → enum::TextureRect.StretchMode`

[texture_rect.cpp, строка 269](../source/scene/ebae570de11b3d.html#f11)

Возвращает значение свойства `stretch_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/texture_rect.cpp](../source/scene/ebae570de11b3d.html)
