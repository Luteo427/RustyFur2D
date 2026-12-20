# SpriteBase3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpriteBase3D.xml)

Узел 2D-спрайта в 3D-среде.

Узел, который отображает информацию о 2D-текстуре в 3D-среде. См. также [Sprite3D](type-Sprite3D.md), где определены многие другие свойства.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-cf1ee63b197ae3"></a>

### `generate_triangle_mesh() → TriangleMesh`

[sprite_3d.cpp, строка 460](../source/scene/65f9883e255929.html#f23)

Модификаторы `const`

Возвращает [TriangleMesh](type-TriangleMesh.md) с вершинами спрайта, соответствующими его текущей конфигурации (например, `axis` и `pixel_size`).

<a id="entry-da9fe4858c0a1a"></a>

### `get_draw_flag(flag: int) → bool`

[sprite_3d.cpp, строка 529](../source/scene/65f9883e255929.html#f25)

Модификаторы `const`

Аргумент `flag` · Перечисление `SpriteBase3D.DrawFlags`

Возвращает значение указанного флага.

<a id="entry-d560db6ff903ec"></a>

### `get_item_rect() → Rect2`

Модификаторы `const`

Возвращает прямоугольник, представляющий этот спрайт.

<a id="entry-bf72dd0d59f605"></a>

### `set_draw_flag(flag: int, enabled: bool) → void`

[sprite_3d.cpp, строка 518](../source/scene/65f9883e255929.html#f24)

Аргумент `flag` · Перечисление `SpriteBase3D.DrawFlags`

Если `true`, указанный флаг будет включен.

## Свойства

<a id="entry-2ed0d0f92bbff3"></a>

### `alpha_antialiasing_edge`

Тип `float` · Запись `set_alpha_antialiasing_edge` · Чтение `get_alpha_antialiasing_edge` · По умолчанию `0.0`

Порог, при котором к альфа-каналу будет применено сглаживание.

<a id="entry-0ff8fda7eb12ec"></a>

### `alpha_antialiasing_mode`

Тип `int` · Запись `set_alpha_antialiasing` · Чтение `get_alpha_antialiasing` · Перечисление `BaseMaterial3D.AlphaAntiAliasing` · По умолчанию `0`

Тип применяемого альфа-сглаживания.

<a id="entry-a4d79966f02e38"></a>

### `alpha_cut`

Тип `int` · Запись `set_alpha_cut_mode` · Чтение `get_alpha_cut_mode` · Перечисление `SpriteBase3D.AlphaCutMode` · По умолчанию `0`

Режим альфа-резки, используемый для спрайта.

<a id="entry-b3e066b2317974"></a>

### `alpha_hash_scale`

Тип `float` · Запись `set_alpha_hash_scale` · Чтение `get_alpha_hash_scale` · По умолчанию `1.0`

Масштаб хеширования для Alpha Hash. Рекомендуемые значения между `0` и `2`.

<a id="entry-5e3c75b3561623"></a>

### `alpha_scissor_threshold`

Тип `float` · Запись `set_alpha_scissor_threshold` · Чтение `get_alpha_scissor_threshold` · По умолчанию `0.5`

Порог, при котором альфа-ножницы будут отбрасывать значения.

<a id="entry-bcc9ad62eafc53"></a>

### `axis`

Тип `int` · Запись `set_axis` · Чтение `get_axis` · Перечисление `Vector3.Axis` · По умолчанию `2`

Направление, в котором обращена лицевая сторона текстуры.

<a id="entry-1702be2312f0ca"></a>

### `billboard`

Тип `int` · Запись `set_billboard_mode` · Чтение `get_billboard_mode` · Перечисление `BaseMaterial3D.BillboardMode` · По умолчанию `0`

Режим билборда для использования со спрайтом.
**Примечание:** Когда билбординг включен и материал также отбрасывает тени, билборды будут обращены **к** камере в сцене при рендеринге теней. В сценах с несколькими камерами предполагаемая тень не может быть определена, и это приведет к неопределенному поведению. Подробности см. в [GitHub Pull Request #72638](https://github.com/godotengine/godot/pull/72638).

<a id="entry-0d32043175b767"></a>

### `centered`

Тип `bool` · Запись `set_centered` · Чтение `is_centered` · По умолчанию `true`

Если `true`, текстура будет центрирована.

<a id="entry-0f6a7c1f27c397"></a>

### `double_sided`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `true`

Если `true`, текстуру можно увидеть и сзади, если `false`, она невидима, если смотреть на нее сзади.

<a id="entry-0f77089e44c51d"></a>

### `fixed_size`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `false`

Если `true`, текстура отображается с тем же размером, независимо от расстояния. Размер текстуры на экране такой же, как если бы камера находилась на расстоянии `1.0` единиц от начала текстуры, независимо от фактического расстояния от камеры. Поле зрения [Camera3D](type-Camera3D.md) (или `Camera3D.size` в ортогональном/усеченном режиме) по-прежнему влияет на размер отрисовываемого спрайта.

<a id="entry-4fde308805f181"></a>

### `flip_h`

Тип `bool` · Запись `set_flip_h` · Чтение `is_flipped_h` · По умолчанию `false`

Если `true`, текстура отражена по горизонтали.

<a id="entry-a855dc2fbbee54"></a>

### `flip_v`

Тип `bool` · Запись `set_flip_v` · Чтение `is_flipped_v` · По умолчанию `false`

Если `true`, текстура отражена по вертикали.

<a id="entry-0504083c2bc9ba"></a>

### `modulate`

Тип `Color` · Запись `set_modulate` · Чтение `get_modulate` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Значение цвета, используемое для *умножения* цветов текстуры. Может использоваться для придания цвета настроению или для имитации цвета окружающего света.
**Примечание:** В отличие от `CanvasItem.modulate` для 2D, цвета со значениями выше `1.0` (сверхяркий) не поддерживаются.
**Примечание:** Если `GeometryInstance3D.material_override` определен в [SpriteBase3D](type-SpriteBase3D.md), переопределение материала должно быть настроено на учет цветов вершин для альбедо. В противном случае цвет, определенный в `modulate`, будет проигнорирован. Для [BaseMaterial3D](type-BaseMaterial3D.md), `BaseMaterial3D.vertex_color_use_as_albedo` должен быть `true`. Для [ShaderMaterial](type-ShaderMaterial.md) `ALBEDO *= COLOR.rgb;` необходимо вставить в функцию шейдера `fragment()`.

<a id="entry-a3ea394c5ef3bf"></a>

### `no_depth_test`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `false`

Если `true`, проверка глубины отключена, и объект будет отрисован в порядке рендеринга.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение отрисовки текстуры.
**Примечание:** При увеличении `offset`.y в Sprite3D спрайт перемещается вверх в мировом пространстве (т. е. +Y вверх).

<a id="entry-bd9cae6d4eb17f"></a>

### `pixel_size`

Тип `float` · Запись `set_pixel_size` · Чтение `get_pixel_size` · По умолчанию `0.01`

Размер ширины одного пикселя спрайта для его масштабирования в 3D.

<a id="entry-fa47ca23636eb6"></a>

### `render_priority`

Тип `int` · Запись `set_render_priority` · Чтение `get_render_priority` · По умолчанию `0`

Устанавливает приоритет рендеринга для спрайта. Объекты с более высоким приоритетом будут сортироваться перед объектами с более низким приоритетом.
**Примечание:** Это применимо только в том случае, если `alpha_cut` установлен на `ALPHA_CUT_DISABLED` (значение по умолчанию).
**Примечание:** Это применимо только к сортировке прозрачных объектов. Это не повлияет на то, как прозрачные объекты сортируются относительно непрозрачных объектов. Это связано с тем, что непрозрачные объекты не сортируются, в то время как прозрачные объекты сортируются сзади вперед (в зависимости от приоритета).

<a id="entry-4757f2d3df29b4"></a>

### `shaded`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `false`

Если `true`, [Light3D](type-Light3D.md) в [Environment](type-Environment.md) оказывает влияние на спрайт.

<a id="entry-7c982369afb62a"></a>

### `texture_filter`

Тип `int` · Запись `set_texture_filter` · Чтение `get_texture_filter` · Перечисление `BaseMaterial3D.TextureFilter` · По умолчанию `3`

Флаги фильтра для текстуры.
**Примечание:** Линейная фильтрация может вызывать артефакты по краям, которые особенно заметны на непрозрачных текстурах. Чтобы этого не произошло, используйте текстуры с прозрачными или идентичными цветами по краям.

<a id="entry-2c4ac7cf3de367"></a>

### `transparent`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `true`

Если `true`, прозрачность текстуры используются, чтобы сделать эти части спрайта невидимыми.

## Константы и перечисления

<a id="entry-e429bed3293475"></a>

### `FLAG_TRANSPARENT`

Значение `0` · Перечисление `DrawFlags`

Если задано, прозрачность текстуры используются, чтобы сделать эти части спрайта невидимыми.

<a id="entry-0c9ce52f64c2d7"></a>

### `FLAG_SHADED`

Значение `1` · Перечисление `DrawFlags`

Если установлено, то освещение в окружающей среде влияет на спрайт.

<a id="entry-cc279f361a5048"></a>

### `FLAG_DOUBLE_SIDED`

Значение `2` · Перечисление `DrawFlags`

Если установлено, то текстура видна и сзади. Если нет, то текстура не видна, если смотреть сзади.

<a id="entry-de305b7cc98985"></a>

### `FLAG_DISABLE_DEPTH_TEST`

Значение `3` · Перечисление `DrawFlags`

Отключает тест глубины, поэтому этот объект рисуется поверх всех остальных. Однако объекты, рисуемые после него в порядке рисования, могут его перекрывать.

<a id="entry-ce3054df7dd608"></a>

### `FLAG_FIXED_SIZE`

Значение `4` · Перечисление `DrawFlags`

Метка масштабируется по глубине, поэтому на экране она всегда отображается одинакового размера.

<a id="entry-cb1d698966d0d3"></a>

### `FLAG_MAX`

Значение `5` · Перечисление `DrawFlags`

Представляет размер перечисления `DrawFlags`.

<a id="entry-d516edb8161e0e"></a>

### `ALPHA_CUT_DISABLED`

Значение `0` · Перечисление `AlphaCutMode`

Этот режим выполняет стандартное альфа-смешивание. Он может отображать полупрозрачные области, но проблемы с сортировкой прозрачности могут быть видны, когда накладываются несколько прозрачных материалов.

<a id="entry-ee1a2ad230c90a"></a>

### `ALPHA_CUT_DISCARD`

Значение `1` · Перечисление `AlphaCutMode`

Этот режим допускает только полностью прозрачные или полностью непрозрачные пиксели. Резкие края будут видны, если не включена какая-либо форма сглаживания экранного пространства (см. `ProjectSettings.rendering/anti_aliasing/quality/screen_space_aa`). С другой стороны, этот режим не страдает от проблем с сортировкой прозрачности, когда накладываются несколько прозрачных материалов. Этот режим также известен как *альфа-тестирование* или *1-битная прозрачность*.

<a id="entry-c42599b0cc5861"></a>

### `ALPHA_CUT_OPAQUE_PREPASS`

Значение `2` · Перечисление `AlphaCutMode`

Этот режим рисует полностью непрозрачные пиксели в предварительном проходе глубины. Это медленнее, чем `ALPHA_CUT_DISABLED` или `ALPHA_CUT_DISCARD`, но позволяет отображать полупрозрачные области и сглаживать края при использовании правильной сортировки.

<a id="entry-f6c95e9f29dddb"></a>

### `ALPHA_CUT_HASH`

Значение `3` · Перечисление `AlphaCutMode`

В этом режиме отрисовка отсекает все значения ниже пространственно-детерминированного порога, остальные остаются непрозрачными.

## Дополнительные методы в дампе Windows

<a id="entry-0c26d99f98ee8c"></a>

### `set_centered(centered: bool) → void`

[sprite_3d.cpp, строка 320](../source/scene/65f9883e255929.html#f4)

Записывает значение свойства `centered`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfd96be491139a"></a>

### `is_centered() → bool`

[sprite_3d.cpp, строка 329](../source/scene/65f9883e255929.html#f5)

Возвращает значение свойства `centered`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[sprite_3d.cpp, строка 333](../source/scene/65f9883e255929.html#f6)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[sprite_3d.cpp, строка 342](../source/scene/65f9883e255929.html#f7)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8ff5f8a5430998"></a>

### `set_flip_h(flip_h: bool) → void`

[sprite_3d.cpp, строка 346](../source/scene/65f9883e255929.html#f8)

Записывает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e68b67aa4383b3"></a>

### `is_flipped_h() → bool`

[sprite_3d.cpp, строка 355](../source/scene/65f9883e255929.html#f9)

Возвращает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f955e46d533fed"></a>

### `set_flip_v(flip_v: bool) → void`

[sprite_3d.cpp, строка 359](../source/scene/65f9883e255929.html#f10)

Записывает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b9f960b91cb68"></a>

### `is_flipped_v() → bool`

[sprite_3d.cpp, строка 368](../source/scene/65f9883e255929.html#f11)

Возвращает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-297027da2a69d1"></a>

### `set_modulate(modulate: Color) → void`

[sprite_3d.cpp, строка 372](../source/scene/65f9883e255929.html#f12)

Записывает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdc3011fb29cbd"></a>

### `get_modulate() → Color`

[sprite_3d.cpp, строка 382](../source/scene/65f9883e255929.html#f13)

Возвращает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06be24a5d7516b"></a>

### `set_render_priority(priority: int) → void`

[sprite_3d.cpp, строка 386](../source/scene/65f9883e255929.html#f14)

Записывает значение свойства `render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-700631d002b264"></a>

### `get_render_priority() → int`

[sprite_3d.cpp, строка 397](../source/scene/65f9883e255929.html#f15)

Возвращает значение свойства `render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d7b8bfd59f1f97"></a>

### `set_pixel_size(pixel_size: float) → void`

[sprite_3d.cpp, строка 401](../source/scene/65f9883e255929.html#f16)

Записывает значение свойства `pixel_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83626ba90cc3f9"></a>

### `get_pixel_size() → float`

[sprite_3d.cpp, строка 410](../source/scene/65f9883e255929.html#f17)

Возвращает значение свойства `pixel_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a15c3fec2fe8a"></a>

### `set_axis(axis: enum::Vector3.Axis) → void`

[sprite_3d.cpp, строка 414](../source/scene/65f9883e255929.html#f18)

Записывает значение свойства `axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e82decb17128e3"></a>

### `get_axis() → enum::Vector3.Axis`

[sprite_3d.cpp, строка 425](../source/scene/65f9883e255929.html#f19)

Возвращает значение свойства `axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6cdc10683d9215"></a>

### `set_alpha_cut_mode(mode: enum::SpriteBase3D.AlphaCutMode) → void`

[sprite_3d.cpp, строка 534](../source/scene/65f9883e255929.html#f26)

Записывает значение свойства `alpha_cut`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-57b999f06b7213"></a>

### `get_alpha_cut_mode() → enum::SpriteBase3D.AlphaCutMode`

[sprite_3d.cpp, строка 545](../source/scene/65f9883e255929.html#f27)

Возвращает значение свойства `alpha_cut`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a829bfd035b864"></a>

### `set_alpha_scissor_threshold(threshold: float) → void`

[sprite_3d.cpp, строка 562](../source/scene/65f9883e255929.html#f30)

Записывает значение свойства `alpha_scissor_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d56aa0c0b4c9f9"></a>

### `get_alpha_scissor_threshold() → float`

[sprite_3d.cpp, строка 571](../source/scene/65f9883e255929.html#f31)

Возвращает значение свойства `alpha_scissor_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-19bea3c5623ca8"></a>

### `set_alpha_hash_scale(threshold: float) → void`

[sprite_3d.cpp, строка 549](../source/scene/65f9883e255929.html#f28)

Записывает значение свойства `alpha_hash_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f4350556a7793b"></a>

### `get_alpha_hash_scale() → float`

[sprite_3d.cpp, строка 558](../source/scene/65f9883e255929.html#f29)

Возвращает значение свойства `alpha_hash_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0958d0b20e3502"></a>

### `set_alpha_antialiasing(alpha_aa: enum::BaseMaterial3D.AlphaAntiAliasing) → void`

[sprite_3d.cpp, строка 575](../source/scene/65f9883e255929.html#f32)

Записывает значение свойства `alpha_antialiasing_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fdc52801a0a3f5"></a>

### `get_alpha_antialiasing() → enum::BaseMaterial3D.AlphaAntiAliasing`

[sprite_3d.cpp, строка 584](../source/scene/65f9883e255929.html#f33)

Возвращает значение свойства `alpha_antialiasing_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3a827cfd3f078"></a>

### `set_alpha_antialiasing_edge(edge: float) → void`

[sprite_3d.cpp, строка 588](../source/scene/65f9883e255929.html#f34)

Записывает значение свойства `alpha_antialiasing_edge`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e037e1f0565f3d"></a>

### `get_alpha_antialiasing_edge() → float`

[sprite_3d.cpp, строка 597](../source/scene/65f9883e255929.html#f35)

Возвращает значение свойства `alpha_antialiasing_edge`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-49a657ec9d1703"></a>

### `set_billboard_mode(mode: enum::BaseMaterial3D.BillboardMode) → void`

[sprite_3d.cpp, строка 601](../source/scene/65f9883e255929.html#f36)

Записывает значение свойства `billboard`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d903c9f7cfec5"></a>

### `get_billboard_mode() → enum::BaseMaterial3D.BillboardMode`

[sprite_3d.cpp, строка 612](../source/scene/65f9883e255929.html#f37)

Возвращает значение свойства `billboard`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d0800759b8f62f"></a>

### `set_texture_filter(mode: enum::BaseMaterial3D.TextureFilter) → void`

[sprite_3d.cpp, строка 616](../source/scene/65f9883e255929.html#f38)

Записывает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7107a136c69d88"></a>

### `get_texture_filter() → enum::BaseMaterial3D.TextureFilter`

[sprite_3d.cpp, строка 625](../source/scene/65f9883e255929.html#f39)

Возвращает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/sprite_3d.cpp](../source/scene/65f9883e255929.html)
- [scene/3d/sprite_3d.h](../source/scene/70cf56639bfafb.html)
