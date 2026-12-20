# Light2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Light2D.xml)

Излучает свет в 2D-среде.

Излучает свет в 2D-среде. Свет определяется цветом, значением энергии, режимом (см. константы) и различными другими параметрами (диапазоном и тенями).

core · Создание экземпляра через ClassDB отключено

## Руководства

- [2D lights and shadows](../manual/tutorials/2d/2d_lights_and_shadows.html)

## Методы

<a id="entry-b90861ccfff7c8"></a>

### `get_height() → float`

[light_2d.cpp, строка 99](../source/scene/e0ff9a16ef4a79.html#f9)

Модификаторы `const`

Возвращает высоту источника света, которая используется в 2D-нормальном отображении. См. `PointLight2D.height` и `DirectionalLight2D.height`.

<a id="entry-8201d498a15f6b"></a>

### `set_height(height: float) → void`

[light_2d.cpp, строка 94](../source/scene/e0ff9a16ef4a79.html#f8)

Устанавливает высоту света, которая используется в 2D-нормальном отображении. См. `PointLight2D.height` и `DirectionalLight2D.height`.

## Свойства

<a id="entry-7790a1e76886df"></a>

### `blend_mode`

Тип `int` · Запись `set_blend_mode` · Чтение `get_blend_mode` · Перечисление `Light2D.BlendMode` · По умолчанию `0`

Режим смешивания Light2D.

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)` · keywords `colour`

[Color](type-Color.md) в Light2D.

<a id="entry-797d092f450920"></a>

### `editor_only`

Тип `bool` · Запись `set_editor_only` · Чтение `is_editor_only` · По умолчанию `false`

Если `true`, Light2D будет отображаться только при редактировании сцены.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Если `true`, Light2D будет излучать свет.

<a id="entry-714144ecbefc80"></a>

### `energy`

Тип `float` · Запись `set_energy` · Чтение `get_energy` · По умолчанию `1.0`

Значение энергии Light2D. Чем больше значение, тем сильнее свет.

<a id="entry-9668112a38c590"></a>

### `range_item_cull_mask`

Тип `int` · Запись `set_item_cull_mask` · Чтение `get_item_cull_mask` · По умолчанию `1`

Маска слоя. Только объекты с соответствующим `CanvasItem.light_mask` будут затронуты Light2D. См. также `shadow_item_cull_mask`, который влияет на то, какие объекты могут отбрасывать тени.
**Примечание:** `range_item_cull_mask` игнорируется [DirectionalLight2D](type-DirectionalLight2D.md), который всегда будет освещать 2D-узел независимо от `CanvasItem.light_mask` 2D-узла.

<a id="entry-bb9617dd900556"></a>

### `range_layer_max`

Тип `int` · Запись `set_layer_range_max` · Чтение `get_layer_range_max` · По умолчанию `0`

Максимальное значение слоя объектов, на которые влияет Light2D.

<a id="entry-d11408ee3cbd1c"></a>

### `range_layer_min`

Тип `int` · Запись `set_layer_range_min` · Чтение `get_layer_range_min` · По умолчанию `0`

Минимальное значение слоя объектов, на которые влияет Light2D.

<a id="entry-78d51735fae604"></a>

### `range_z_max`

Тип `int` · Запись `set_z_range_max` · Чтение `get_z_range_max` · По умолчанию `1024`

Максимальное значение `z` объектов, на которые влияет Light2D.

<a id="entry-81e5c34a5e45d0"></a>

### `range_z_min`

Тип `int` · Запись `set_z_range_min` · Чтение `get_z_range_min` · По умолчанию `-1024`

Минимальное значение `z` объектов, на которые влияет Light2D.

<a id="entry-1d7a4692e73c74"></a>

### `shadow_color`

Тип `Color` · Запись `set_shadow_color` · Чтение `get_shadow_color` · По умолчанию `Color(0, 0, 0, 0)`

[Color](type-Color.md) теней, отбрасываемых Light2D.

<a id="entry-b1d725a24a3284"></a>

### `shadow_enabled`

Тип `bool` · Запись `set_shadow_enabled` · Чтение `is_shadow_enabled` · По умолчанию `false`

Если `true`, Light2D будет отбрасывать тени.

<a id="entry-a21cb9b627d1a2"></a>

### `shadow_filter`

Тип `int` · Запись `set_shadow_filter` · Чтение `get_shadow_filter` · Перечисление `Light2D.ShadowFilter` · По умолчанию `0`

Тип фильтра теней.

<a id="entry-7e6241c8266d66"></a>

### `shadow_filter_smooth`

Тип `float` · Запись `set_shadow_smooth` · Чтение `get_shadow_smooth` · По умолчанию `0.0`

Значение сглаживания для теней. Более высокие значения приведут к более мягким теням за счет видимых полос, которые могут появиться при рендеринге теней. `shadow_filter_smooth` имеет эффект только в том случае, если `shadow_filter` равен `SHADOW_FILTER_PCF5` или `SHADOW_FILTER_PCF13`.

<a id="entry-ca4c5802f84bb7"></a>

### `shadow_item_cull_mask`

Тип `int` · Запись `set_item_shadow_cull_mask` · Чтение `get_item_shadow_cull_mask` · По умолчанию `1`

Маска тени. Используется с [LightOccluder2D](type-LightOccluder2D.md) для отбрасывания теней. Только окклюдеры с соответствующим `CanvasItem.light_mask` будут отбрасывать тени. См. также `range_item_cull_mask`, который влияет на то, какие объекты могут *получать* свет.

## Константы и перечисления

<a id="entry-18e42dc09db8b3"></a>

### `SHADOW_FILTER_NONE`

Значение `0` · Перечисление `ShadowFilter`

Фильтр не применяется к карте теней. Это обеспечивает жесткие края теней и является самым быстрым для рендеринга. См. `shadow_filter`.

<a id="entry-17576536ea4e30"></a>

### `SHADOW_FILTER_PCF5`

Значение `1` · Перечисление `ShadowFilter`

Фильтрация сближения процентов (5 образцов) применяется к карте теней. Это медленнее по сравнению с жестким рендерингом теней. См. `shadow_filter`.

<a id="entry-d9dce4ebc683e4"></a>

### `SHADOW_FILTER_PCF13`

Значение `2` · Перечисление `ShadowFilter`

Фильтрация сближения процентов (13 образцов) применяется к карте теней. Это самый медленный режим фильтрации теней, и его следует использовать экономно. См. `shadow_filter`.

<a id="entry-1ad924c24769e8"></a>

### `BLEND_MODE_ADD`

Значение `0` · Перечисление `BlendMode`

Добавляет значение пикселей, соответствующих Light2D, к значениям пикселей под ним. Это обычное поведение света.

<a id="entry-3fba90c7bf608a"></a>

### `BLEND_MODE_SUB`

Значение `1` · Перечисление `BlendMode`

Вычитает значение пикселей, соответствующих Light2D, из значений пикселей под ним, что приводит к эффекту инвертированного света.

<a id="entry-a214b6ec60154c"></a>

### `BLEND_MODE_MIX`

Значение `2` · Перечисление `BlendMode`

Смешиваем значения пикселей, соответствующих Light2D, со значениями пикселей под ним с помощью линейной интерполяции.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[light_2d.cpp, строка 67](../source/scene/e0ff9a16ef4a79.html#f2)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[light_2d.cpp, строка 72](../source/scene/e0ff9a16ef4a79.html#f3)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4aa13546183b16"></a>

### `set_editor_only(editor_only: bool) → void`

[light_2d.cpp, строка 76](../source/scene/e0ff9a16ef4a79.html#f4)

Записывает значение свойства `editor_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f1054f9b936e2"></a>

### `is_editor_only() → bool`

[light_2d.cpp, строка 81](../source/scene/e0ff9a16ef4a79.html#f5)

Возвращает значение свойства `editor_only`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[light_2d.cpp, строка 85](../source/scene/e0ff9a16ef4a79.html#f6)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[light_2d.cpp, строка 90](../source/scene/e0ff9a16ef4a79.html#f7)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f56dd08289840f"></a>

### `set_energy(energy: float) → void`

[light_2d.cpp, строка 103](../source/scene/e0ff9a16ef4a79.html#f10)

Записывает значение свойства `energy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-db93488ccf55fe"></a>

### `get_energy() → float`

[light_2d.cpp, строка 108](../source/scene/e0ff9a16ef4a79.html#f11)

Возвращает значение свойства `energy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-caf384ada7ef66"></a>

### `set_z_range_min(z: int) → void`

[light_2d.cpp, строка 112](../source/scene/e0ff9a16ef4a79.html#f12)

Записывает значение свойства `range_z_min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-61f86a6b0d37e2"></a>

### `get_z_range_min() → int`

[light_2d.cpp, строка 117](../source/scene/e0ff9a16ef4a79.html#f13)

Возвращает значение свойства `range_z_min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f346f8a4a407d9"></a>

### `set_z_range_max(z: int) → void`

[light_2d.cpp, строка 121](../source/scene/e0ff9a16ef4a79.html#f14)

Записывает значение свойства `range_z_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3b2c3877a981e"></a>

### `get_z_range_max() → int`

[light_2d.cpp, строка 126](../source/scene/e0ff9a16ef4a79.html#f15)

Возвращает значение свойства `range_z_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8fd6c5e6b269a9"></a>

### `set_layer_range_min(layer: int) → void`

[light_2d.cpp, строка 130](../source/scene/e0ff9a16ef4a79.html#f16)

Записывает значение свойства `range_layer_min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-82f7f6c4670ccb"></a>

### `get_layer_range_min() → int`

[light_2d.cpp, строка 135](../source/scene/e0ff9a16ef4a79.html#f17)

Возвращает значение свойства `range_layer_min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-423ad8b94d4e0e"></a>

### `set_layer_range_max(layer: int) → void`

[light_2d.cpp, строка 139](../source/scene/e0ff9a16ef4a79.html#f18)

Записывает значение свойства `range_layer_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6b63e9f5402560"></a>

### `get_layer_range_max() → int`

[light_2d.cpp, строка 144](../source/scene/e0ff9a16ef4a79.html#f19)

Возвращает значение свойства `range_layer_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-365e96d8dab3c2"></a>

### `set_item_cull_mask(item_cull_mask: int) → void`

[light_2d.cpp, строка 148](../source/scene/e0ff9a16ef4a79.html#f20)

Записывает значение свойства `range_item_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-be44140dfb4c62"></a>

### `get_item_cull_mask() → int`

[light_2d.cpp, строка 153](../source/scene/e0ff9a16ef4a79.html#f21)

Возвращает значение свойства `range_item_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c24e7bc734c68"></a>

### `set_item_shadow_cull_mask(item_shadow_cull_mask: int) → void`

[light_2d.cpp, строка 157](../source/scene/e0ff9a16ef4a79.html#f22)

Записывает значение свойства `shadow_item_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4449a16a2a87eb"></a>

### `get_item_shadow_cull_mask() → int`

[light_2d.cpp, строка 162](../source/scene/e0ff9a16ef4a79.html#f23)

Возвращает значение свойства `shadow_item_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-932955c451ba55"></a>

### `set_shadow_enabled(enabled: bool) → void`

[light_2d.cpp, строка 166](../source/scene/e0ff9a16ef4a79.html#f24)

Записывает значение свойства `shadow_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bb5b91052c6833"></a>

### `is_shadow_enabled() → bool`

[light_2d.cpp, строка 171](../source/scene/e0ff9a16ef4a79.html#f25)

Возвращает значение свойства `shadow_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f0d6d6f10f5f79"></a>

### `set_shadow_smooth(smooth: float) → void`

[light_2d.cpp, строка 241](../source/scene/e0ff9a16ef4a79.html#f34)

Записывает значение свойства `shadow_filter_smooth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-917b060dd81729"></a>

### `get_shadow_smooth() → float`

[light_2d.cpp, строка 246](../source/scene/e0ff9a16ef4a79.html#f35)

Возвращает значение свойства `shadow_filter_smooth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8e8b220c5f9bd"></a>

### `set_shadow_filter(filter: enum::Light2D.ShadowFilter) → void`

[light_2d.cpp, строка 175](../source/scene/e0ff9a16ef4a79.html#f26)

Записывает значение свойства `shadow_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-263e07ce14cd98"></a>

### `get_shadow_filter() → enum::Light2D.ShadowFilter`

[light_2d.cpp, строка 182](../source/scene/e0ff9a16ef4a79.html#f27)

Возвращает значение свойства `shadow_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-507f00835ed461"></a>

### `set_shadow_color(shadow_color: Color) → void`

[light_2d.cpp, строка 186](../source/scene/e0ff9a16ef4a79.html#f28)

Записывает значение свойства `shadow_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fa5265836e5579"></a>

### `get_shadow_color() → Color`

[light_2d.cpp, строка 191](../source/scene/e0ff9a16ef4a79.html#f29)

Возвращает значение свойства `shadow_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8f27a2ccdbc6c9"></a>

### `set_blend_mode(mode: enum::Light2D.BlendMode) → void`

[light_2d.cpp, строка 195](../source/scene/e0ff9a16ef4a79.html#f30)

Записывает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a301fbe7c0e9be"></a>

### `get_blend_mode() → enum::Light2D.BlendMode`

[light_2d.cpp, строка 200](../source/scene/e0ff9a16ef4a79.html#f31)

Возвращает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/light_2d.cpp](../source/scene/e0ff9a16ef4a79.html)
- [scene/2d/light_2d.h](../source/scene/444e4b7a773af5.html)
