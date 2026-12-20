# Sprite2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Sprite2D.xml)

Универсальный узел спрайта.

Узел, отображающий 2D-текстуру. Отображаемая текстура может быть областью из более крупной текстуры атласа или кадром из анимации спрайт-листа.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Instancing Demo](https://godotengine.org/asset-library/asset/2716)

## Методы

<a id="entry-7e0472bf397443"></a>

### `get_rect() → Rect2`

[sprite_2d.cpp, строка 442](../source/scene/ca26c3d8eaf5e2.html#f41)

Модификаторы `const`

Возвращает [Rect2](type-Rect2.md), представляющий границу Sprite2D в локальных координатах.
**Пример:** Определить, был ли нажат Sprite2D:



```gdscript
func _input(event):
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		if get_rect().has_point(to_local(event.position)):
			print("Нажато!")
```




```csharp
public override void _Input(InputEvent @event)
{
	if (@event is InputEventMouseButton inputEventMouse)
	{
		if (inputEventMouse.Pressed && inputEventMouse.ButtonIndex == MouseButton.Left)
		{
			if (GetRect().HasPoint(ToLocal(inputEventMouse.Position)))
			{
				GD.Print("Нажато!");
			}
		}
	}
}
```

<a id="entry-41758db3fe6d86"></a>

### `is_pixel_opaque(pos: Vector2) → bool`

[sprite_2d.cpp, строка 378](../source/scene/ca26c3d8eaf5e2.html#f37)

Модификаторы `const`

Возвращает `true`, если пиксель в заданной позиции непрозрачен, `false` в противном случае. Также возвращает `false`, если заданная позиция выходит за пределы допустимых значений или `texture` этого спрайта равна `null`. `pos` — локальные координаты.

## Свойства

<a id="entry-0d32043175b767"></a>

### `centered`

Тип `bool` · Запись `set_centered` · Чтение `is_centered` · По умолчанию `true`

Если `true`, текстура центрирована.
**Примечание:** В играх с пиксельной эстетикой текстуры могут выглядеть деформированными при центрировании. Это вызвано их положением между пикселями. Чтобы предотвратить это, установите это свойство на `false` или рассмотрите возможность включения `ProjectSettings.rendering/2d/snap/snap_2d_vertices_to_pixel` и `ProjectSettings.rendering/2d/snap/snap_2d_transforms_to_pixel`.

<a id="entry-4fde308805f181"></a>

### `flip_h`

Тип `bool` · Запись `set_flip_h` · Чтение `is_flipped_h` · По умолчанию `false`

Если `true`, текстура отражена по горизонтали.

<a id="entry-a855dc2fbbee54"></a>

### `flip_v`

Тип `bool` · Запись `set_flip_v` · Чтение `is_flipped_v` · По умолчанию `false`

Если `true`, текстура отражена по вертикали.

<a id="entry-87b47fa731476a"></a>

### `frame`

Тип `int` · Запись `set_frame` · Чтение `get_frame` · По умолчанию `0`

Текущий кадр для отображения из таблицы спрайтов. `hframes` или `vframes` должны быть больше 1. Это свойство автоматически корректируется, когда `hframes` или `vframes` изменяются, чтобы продолжать указывать на тот же визуальный кадр (тот же столбец и строку). Если это невозможно, это значение сбрасывается до `0`.

<a id="entry-0f194e5dee900a"></a>

### `frame_coords`

Тип `Vector2i` · Запись `set_frame_coords` · Чтение `get_frame_coords` · По умолчанию `Vector2i(0, 0)`

Координаты кадра для отображения из таблицы спрайтов. Это псевдоним для свойства `frame`. `hframes` или `vframes` должны быть больше 1.

<a id="entry-f655b09e11bafe"></a>

### `hframes`

Тип `int` · Запись `set_hframes` · Чтение `get_hframes` · По умолчанию `1`

Количество столбцов в таблице спрайтов. При изменении этого свойства `frame` корректируется так, чтобы сохранялась та же визуальная рамка (та же строка и столбец). Если это невозможно, `frame` сбрасывается до `0`.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение отрисовки текстуры.
**Примечание:** При увеличении `offset`.y в Sprite2D спрайт перемещается вниз на экране (т. е. +Y — вниз).

<a id="entry-d2da2ce2950dc1"></a>

### `region_enabled`

Тип `bool` · Запись `set_region_enabled` · Чтение `is_region_enabled` · По умолчанию `false`

Если `true`, текстура вырезается из более крупной текстуры атласа. См. `region_rect`.
**Примечание:** При использовании пользовательского [Shader](type-Shader.md) в [Sprite2D](type-Sprite2D.md) встроенный шейдер `UV` будет ссылаться на всё пространство текстуры. Вместо этого используйте встроенный шейдер `REGION_RECT` для получения текущей видимой области, заданной в `region_rect`. Подробнее см. [Шейдеры CanvasItem](../manual/tutorials/shaders/shader_reference/canvas_item_shader.html).

<a id="entry-6378e5583e28f9"></a>

### `region_filter_clip_enabled`

Тип `bool` · Запись `set_region_filter_clip_enabled` · Чтение `is_region_filter_clip_enabled` · По умолчанию `false`

Если `true`, область за пределами `region_rect` обрезается, чтобы избежать просачивания окружающих пикселей текстуры. `region_enabled` должно быть `true`.

<a id="entry-c7a15735fc9e59"></a>

### `region_rect`

Тип `Rect2` · Запись `set_region_rect` · Чтение `get_region_rect` · По умолчанию `Rect2(0, 0, 0, 0)`

Область текстуры атласа для отображения. `region_enabled` должен быть `true`.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md) объект для рисования.

<a id="entry-bc04594104301c"></a>

### `vframes`

Тип `int` · Запись `set_vframes` · Чтение `get_vframes` · По умолчанию `1`

Количество строк в таблице спрайтов. При изменении этого свойства `frame` корректируется так, чтобы сохранялась та же визуальная рамка (та же строка и столбец). Если это невозможно, `frame` сбрасывается до `0`.

## Сигналы

<a id="entry-1a5c815cb053e5"></a>

### `frame_changed()`

Выдается при изменении `frame`.

<a id="entry-1e009872b4e90d"></a>

### `texture_changed()`

Выдается при изменении `texture`.

## Дополнительные методы в дампе Windows

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[sprite_2d.cpp, строка 177](../source/scene/ca26c3d8eaf5e2.html#f13)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[sprite_2d.cpp, строка 197](../source/scene/ca26c3d8eaf5e2.html#f14)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c26d99f98ee8c"></a>

### `set_centered(centered: bool) → void`

[sprite_2d.cpp, строка 201](../source/scene/ca26c3d8eaf5e2.html#f15)

Записывает значение свойства `centered`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfd96be491139a"></a>

### `is_centered() → bool`

[sprite_2d.cpp, строка 211](../source/scene/ca26c3d8eaf5e2.html#f16)

Возвращает значение свойства `centered`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[sprite_2d.cpp, строка 215](../source/scene/ca26c3d8eaf5e2.html#f17)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[sprite_2d.cpp, строка 225](../source/scene/ca26c3d8eaf5e2.html#f18)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8ff5f8a5430998"></a>

### `set_flip_h(flip_h: bool) → void`

[sprite_2d.cpp, строка 229](../source/scene/ca26c3d8eaf5e2.html#f19)

Записывает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e68b67aa4383b3"></a>

### `is_flipped_h() → bool`

[sprite_2d.cpp, строка 238](../source/scene/ca26c3d8eaf5e2.html#f20)

Возвращает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f955e46d533fed"></a>

### `set_flip_v(flip_v: bool) → void`

[sprite_2d.cpp, строка 242](../source/scene/ca26c3d8eaf5e2.html#f21)

Записывает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b9f960b91cb68"></a>

### `is_flipped_v() → bool`

[sprite_2d.cpp, строка 251](../source/scene/ca26c3d8eaf5e2.html#f22)

Возвращает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b6b1648601d1e"></a>

### `set_region_enabled(enabled: bool) → void`

[sprite_2d.cpp, строка 255](../source/scene/ca26c3d8eaf5e2.html#f23)

Записывает значение свойства `region_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7358b5b9772d12"></a>

### `is_region_enabled() → bool`

[sprite_2d.cpp, строка 265](../source/scene/ca26c3d8eaf5e2.html#f24)

Возвращает значение свойства `region_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5fc9d36fa10c42"></a>

### `set_region_rect(rect: Rect2) → void`

[sprite_2d.cpp, строка 269](../source/scene/ca26c3d8eaf5e2.html#f25)

Записывает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1e3dcf23f3a95"></a>

### `get_region_rect() → Rect2`

[sprite_2d.cpp, строка 281](../source/scene/ca26c3d8eaf5e2.html#f26)

Возвращает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a7da691f1b472d"></a>

### `set_region_filter_clip_enabled(enabled: bool) → void`

[sprite_2d.cpp, строка 285](../source/scene/ca26c3d8eaf5e2.html#f27)

Записывает значение свойства `region_filter_clip_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-acb0e167b7c5f9"></a>

### `is_region_filter_clip_enabled() → bool`

[sprite_2d.cpp, строка 294](../source/scene/ca26c3d8eaf5e2.html#f28)

Возвращает значение свойства `region_filter_clip_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c2590f2dae0a7"></a>

### `set_frame(frame: int) → void`

[sprite_2d.cpp, строка 298](../source/scene/ca26c3d8eaf5e2.html#f29)

Записывает значение свойства `frame`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26705a94a5140c"></a>

### `get_frame() → int`

[sprite_2d.cpp, строка 310](../source/scene/ca26c3d8eaf5e2.html#f30)

Возвращает значение свойства `frame`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-41520ffab26a74"></a>

### `set_frame_coords(coords: Vector2i) → void`

[sprite_2d.cpp, строка 314](../source/scene/ca26c3d8eaf5e2.html#f31)

Записывает значение свойства `frame_coords`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1afa7ba51513b"></a>

### `get_frame_coords() → Vector2i`

[sprite_2d.cpp, строка 321](../source/scene/ca26c3d8eaf5e2.html#f32)

Возвращает значение свойства `frame_coords`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b688fd61a50191"></a>

### `set_vframes(vframes: int) → void`

[sprite_2d.cpp, строка 325](../source/scene/ca26c3d8eaf5e2.html#f33)

Записывает значение свойства `vframes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-64cb53441c2e07"></a>

### `get_vframes() → int`

[sprite_2d.cpp, строка 342](../source/scene/ca26c3d8eaf5e2.html#f34)

Возвращает значение свойства `vframes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b023640436cca"></a>

### `set_hframes(hframes: int) → void`

[sprite_2d.cpp, строка 346](../source/scene/ca26c3d8eaf5e2.html#f35)

Записывает значение свойства `hframes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7aa244536b64ec"></a>

### `get_hframes() → int`

[sprite_2d.cpp, строка 374](../source/scene/ca26c3d8eaf5e2.html#f36)

Возвращает значение свойства `hframes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/sprite_2d.cpp](../source/scene/ca26c3d8eaf5e2.html)
