# Sprite3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SpriteBase3D](type-SpriteBase3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Sprite3D.xml)

Узел 2D-спрайта в 3D-мире.

Узел, отображающий 2D-текстуру в 3D-среде. Отображаемая текстура может быть областью из более крупной текстуры атласа или кадром из анимации спрайт-листа. См. также [SpriteBase3D](type-SpriteBase3D.md), где определены такие свойства, как режим билборда.

core · Создание экземпляра через ClassDB доступно

## Свойства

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

<a id="entry-d2da2ce2950dc1"></a>

### `region_enabled`

Тип `bool` · Запись `set_region_enabled` · Чтение `is_region_enabled` · По умолчанию `false`

Если `true`, спрайт будет использовать `region_rect` и отображать только указанную часть своей текстуры.

<a id="entry-c7a15735fc9e59"></a>

### `region_rect`

Тип `Rect2` · Запись `set_region_rect` · Чтение `get_region_rect` · По умолчанию `Rect2(0, 0, 0, 0)`

Область текстуры атласа для отображения. `region_enabled` должен быть `true`.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md) объект для рисования. Если используется `GeometryInstance3D.material_override`, это будет переопределено. Информация о размере по-прежнему используется.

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

[sprite_3d.cpp, строка 832](../source/scene/65f9883e255929.html#f44)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[sprite_3d.cpp, строка 848](../source/scene/65f9883e255929.html#f45)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b6b1648601d1e"></a>

### `set_region_enabled(enabled: bool) → void`

[sprite_3d.cpp, строка 852](../source/scene/65f9883e255929.html#f46)

Записывает значение свойства `region_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7358b5b9772d12"></a>

### `is_region_enabled() → bool`

[sprite_3d.cpp, строка 862](../source/scene/65f9883e255929.html#f47)

Возвращает значение свойства `region_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5fc9d36fa10c42"></a>

### `set_region_rect(rect: Rect2) → void`

[sprite_3d.cpp, строка 866](../source/scene/65f9883e255929.html#f48)

Записывает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1e3dcf23f3a95"></a>

### `get_region_rect() → Rect2`

[sprite_3d.cpp, строка 877](../source/scene/65f9883e255929.html#f49)

Возвращает значение свойства `region_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c2590f2dae0a7"></a>

### `set_frame(frame: int) → void`

[sprite_3d.cpp, строка 881](../source/scene/65f9883e255929.html#f50)

Записывает значение свойства `frame`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26705a94a5140c"></a>

### `get_frame() → int`

[sprite_3d.cpp, строка 893](../source/scene/65f9883e255929.html#f51)

Возвращает значение свойства `frame`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-41520ffab26a74"></a>

### `set_frame_coords(coords: Vector2i) → void`

[sprite_3d.cpp, строка 897](../source/scene/65f9883e255929.html#f52)

Записывает значение свойства `frame_coords`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1afa7ba51513b"></a>

### `get_frame_coords() → Vector2i`

[sprite_3d.cpp, строка 904](../source/scene/65f9883e255929.html#f53)

Возвращает значение свойства `frame_coords`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b688fd61a50191"></a>

### `set_vframes(vframes: int) → void`

[sprite_3d.cpp, строка 908](../source/scene/65f9883e255929.html#f54)

Записывает значение свойства `vframes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-64cb53441c2e07"></a>

### `get_vframes() → int`

[sprite_3d.cpp, строка 923](../source/scene/65f9883e255929.html#f55)

Возвращает значение свойства `vframes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b023640436cca"></a>

### `set_hframes(hframes: int) → void`

[sprite_3d.cpp, строка 927](../source/scene/65f9883e255929.html#f56)

Записывает значение свойства `hframes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7aa244536b64ec"></a>

### `get_hframes() → int`

[sprite_3d.cpp, строка 953](../source/scene/65f9883e255929.html#f57)

Возвращает значение свойства `hframes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/sprite_3d.cpp](../source/scene/65f9883e255929.html)
