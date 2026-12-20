# CanvasGroup

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CanvasGroup.xml)

Объединяет несколько 2D-узлов в одну операцию рисования.

Дочерние узлы [CanvasItem](type-CanvasItem.md) группы [CanvasGroup](type-CanvasGroup.md) отрисовываются как единый объект. Это позволяет, например, отрисовывать перекрывающиеся полупрозрачные 2D-узлы, не делая перекрывающиеся участки более непрозрачными, чем предполагалось (для достижения этого эффекта установите свойство `CanvasItem.self_modulate` для [CanvasGroup](type-CanvasGroup.md)).
**Примечание:** [CanvasGroup](type-CanvasGroup.md) использует пользовательский шейдер для чтения из буфера фона для отрисовки своих дочерних элементов. Присвоение [Material](type-Material.md) группе [CanvasGroup](type-CanvasGroup.md) переопределяет встроенный шейдер. Чтобы воспроизвести поведение встроенного шейдера в пользовательском [Shader](type-Shader.md), используйте следующее:


```
shader_type canvas_item;
render_mode unshaded;

uniform sampler2D screen_texture : hint_screen_texture, repeat_disable, filter_nearest;

void fragment() {
	vec4 c = textureLod(screen_texture, SCREEN_UV, 0.0);

	if (c.a > 0.0001) {
		c.rgb /= c.a;
	}

	COLOR *= c;
}
```


**Примечание:** Поскольку [CanvasGroup](type-CanvasGroup.md) и `CanvasItem.clip_children` используют буфер заднего вида, дочерние элементы [CanvasGroup](type-CanvasGroup.md), у которых `CanvasItem.clip_children` установлено на значение, отличное от `CanvasItem.CLIP_CHILDREN_DISABLED`, не будут работать корректно.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-789100feab73f2"></a>

### `clear_margin`

Тип `float` · Запись `set_clear_margin` · Чтение `get_clear_margin` · По умолчанию `10.0`

Устанавливает размер поля, используемого для расширения очищаемого прямоугольника этого [CanvasGroup](type-CanvasGroup.md). Это расширяет область заднего буфера, которая будет использоваться [CanvasGroup](type-CanvasGroup.md). Меньшее поле уменьшит область используемого заднего буфера, что может повысить производительность, однако, если включен `use_mipmaps`, небольшое поле может привести к ошибкам mipmap на краю [CanvasGroup](type-CanvasGroup.md). Соответственно, его следует оставить как можно меньше, но следует увеличить, если по краям группы холстов появляются артефакты.

<a id="entry-97172ba780dca8"></a>

### `fit_margin`

Тип `float` · Запись `set_fit_margin` · Чтение `get_fit_margin` · По умолчанию `10.0`

Устанавливает размер поля, используемого для расширения отрисовываемого прямоугольника этого [CanvasGroup](type-CanvasGroup.md). Размер [CanvasGroup](type-CanvasGroup.md) определяется путем подгонки прямоугольника вокруг его дочерних элементов, а затем расширения этого прямоугольника на `fit_margin`. Это увеличивает как используемую область заднего буфера, так и область, охватываемую [CanvasGroup](type-CanvasGroup.md), что может снизить производительность. Это должно быть как можно меньше и должно расширяться только тогда, когда требуется увеличенный размер (например, для пользовательских эффектов шейдера).

<a id="entry-3c6827684019c3"></a>

### `use_mipmaps`

Тип `bool` · Запись `set_use_mipmaps` · Чтение `is_using_mipmaps` · По умолчанию `false`

Если `true`, вычисляет mip-карты для заднего буфера перед рисованием [CanvasGroup](type-CanvasGroup.md), чтобы mip-карты можно было использовать в пользовательском [ShaderMaterial](type-ShaderMaterial.md), прикрепленном к [CanvasGroup](type-CanvasGroup.md). Генерация mip-карт снижает производительность, поэтому ее не следует включать, если это не требуется.

## Дополнительные методы в дампе Windows

<a id="entry-c954e9358751be"></a>

### `set_fit_margin(fit_margin: float) → void`

[canvas_group.cpp, строка 36](../source/scene/72c2ce3f7be93e.html#f0)

Записывает значение свойства `fit_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4dbd5d20a54fa9"></a>

### `get_fit_margin() → float`

[canvas_group.cpp, строка 45](../source/scene/72c2ce3f7be93e.html#f1)

Возвращает значение свойства `fit_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dd0fdf6cc182c9"></a>

### `set_clear_margin(clear_margin: float) → void`

[canvas_group.cpp, строка 49](../source/scene/72c2ce3f7be93e.html#f2)

Записывает значение свойства `clear_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e3bde24446f64"></a>

### `get_clear_margin() → float`

[canvas_group.cpp, строка 58](../source/scene/72c2ce3f7be93e.html#f3)

Возвращает значение свойства `clear_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cff45ee8dbb73b"></a>

### `set_use_mipmaps(use_mipmaps: bool) → void`

[canvas_group.cpp, строка 62](../source/scene/72c2ce3f7be93e.html#f4)

Записывает значение свойства `use_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ba5595264ca64"></a>

### `is_using_mipmaps() → bool`

[canvas_group.cpp, строка 66](../source/scene/72c2ce3f7be93e.html#f5)

Возвращает значение свойства `use_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/canvas_group.cpp](../source/scene/72c2ce3f7be93e.html)
