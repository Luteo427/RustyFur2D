# VisualInstance3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VisualInstance3D.xml)

Родительский элемент всех визуальных 3D-узлов.

[VisualInstance3D](type-VisualInstance3D.md) используется для подключения ресурса к визуальному представлению. Все визуальные 3D-узлы наследуются от [VisualInstance3D](type-VisualInstance3D.md). В общем случае не следует обращаться к свойствам [VisualInstance3D](type-VisualInstance3D.md) напрямую, поскольку к ним обращаются и управляют узлы, наследующие от [VisualInstance3D](type-VisualInstance3D.md). [VisualInstance3D](type-VisualInstance3D.md) — это представление узла экземпляра [RenderingServer](type-RenderingServer.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-35b0956abcb0c9"></a>

### `_get_aabb() → AABB`

Модификаторы `virtual const`

Даёт реализации возможность вернуть локальный ограничивающий объём визуального объекта.

<a id="entry-7b2f16832a5684"></a>

### `get_aabb() → AABB`

[visual_instance_3d.cpp, строка 42](../source/scene/c2c3402c3f5252.html#f0)

Модификаторы `const`

Возвращает [AABB](type-AABB.md) (также известный как ограничивающий прямоугольник) для этого [VisualInstance3D](type-VisualInstance3D.md).

<a id="entry-f13e382b66c736"></a>

### `get_base() → RID`

[visual_instance_3d.cpp, строка 201](../source/scene/c2c3402c3f5252.html#f16)

Модификаторы `const`

Возвращает RID ресурса, связанного с этим [VisualInstance3D](type-VisualInstance3D.md). Например, если Node — это [MeshInstance3D](type-MeshInstance3D.md), это вернет RID связанного [Mesh](type-Mesh.md).

<a id="entry-f2fe4e8a8fec53"></a>

### `get_instance() → RID`

[visual_instance_3d.cpp, строка 126](../source/scene/c2c3402c3f5252.html#f5)

Модификаторы `const`

Возвращает RID этого экземпляра. Этот RID совпадает с RID, возвращаемым `RenderingServer.instance_create`. Этот RID необходим, если вы хотите вызывать функции [RenderingServer](type-RenderingServer.md) непосредственно на этом [VisualInstance3D](type-VisualInstance3D.md).

<a id="entry-c81eb6035e100f"></a>

### `get_layer_mask_value(layer_number: int) → bool`

[visual_instance_3d.cpp, строка 151](../source/scene/c2c3402c3f5252.html#f9)

Модификаторы `const`

Возвращает, включен ли указанный слой из `layers`, учитывая `layer_number` от 1 до 20.

<a id="entry-2eaf1ee465ab3a"></a>

### `set_base(base: RID) → void`

[visual_instance_3d.cpp, строка 196](../source/scene/c2c3402c3f5252.html#f15)

Устанавливает ресурс, который инстанцируется этим [VisualInstance3D](type-VisualInstance3D.md), что изменяет то, как движок обрабатывает [VisualInstance3D](type-VisualInstance3D.md) под капотом. Эквивалентно `RenderingServer.instance_set_base`.

<a id="entry-2c4796bbc3c8d6"></a>

### `set_layer_mask_value(layer_number: int, value: bool) → void`

[visual_instance_3d.cpp, строка 139](../source/scene/c2c3402c3f5252.html#f8)

На основе `value` включает или отключает указанный слой в `layers` при заданном `layer_number` от 1 до 20.

## Свойства

<a id="entry-557e3943180548"></a>

### `layers`

Тип `int` · Запись `set_layer_mask` · Чтение `get_layer_mask` · По умолчанию `1`

Слои рендеринга, на которых нарисован этот [VisualInstance3D](type-VisualInstance3D.md).
Этот объект будет виден только для [Camera3D](type-Camera3D.md), чья маска отбраковки включает любой из слоев рендеринга, на который установлен этот [VisualInstance3D](type-VisualInstance3D.md).
Для [Light3D](type-Light3D.md) это можно использовать для управления тем, на какие [VisualInstance3D](type-VisualInstance3D.md) влияет определенный свет. Для [GPUParticles3D](type-GPUParticles3D.md) это можно использовать для управления тем, на какие частицы влияет определенный аттрактор. Для [Decal](type-Decal.md) это можно использовать для управления тем, на какие [VisualInstance3D](type-VisualInstance3D.md) влияет определенный декаль.
Чтобы упростить настройку `layers` с помощью скрипта, используйте `get_layer_mask_value` и `set_layer_mask_value`.
**Примечание:** [VoxelGI](type-VoxelGI.md), SDFGI и [LightmapGI](type-LightmapGI.md) всегда будут учитывать все слои, чтобы определить, что влияет на глобальное освещение. Если это проблема, установите `GeometryInstance3D.gi_mode` на `GeometryInstance3D.GI_MODE_DISABLED` для сеток и `Light3D.light_bake_mode` на `Light3D.BAKE_DISABLED` для источников света, чтобы исключить их из глобального освещения.

<a id="entry-7a825d92d4ea46"></a>

### `sorting_offset`

Тип `float` · Запись `set_sorting_offset` · Чтение `get_sorting_offset` · По умолчанию `0.0`

Величина, на которую будет скорректирована глубина этого [VisualInstance3D](type-VisualInstance3D.md) при сортировке по глубине. Использует те же единицы, что и движок (обычно это метры). Если настроить его на большее значение, [VisualInstance3D](type-VisualInstance3D.md) будет надежно рисовать поверх других [VisualInstance3D](type-VisualInstance3D.md), которые в противном случае расположены в том же месте. Чтобы гарантировать, что он всегда рисует поверх других объектов вокруг него (не расположенных в том же месте), установите значение больше расстояния между этим [VisualInstance3D](type-VisualInstance3D.md) и другими близлежащими [VisualInstance3D](type-VisualInstance3D.md).

<a id="entry-ce2919e4de42b3"></a>

### `sorting_use_aabb_center`

Тип `bool` · Запись `set_sorting_use_aabb_center` · Чтение `is_sorting_use_aabb_center`

Если `true`, объект сортируется на основе центра [AABB](type-AABB.md). В противном случае объект будет сортироваться на основе глобальной позиции.
Сортировка на основе центра [AABB](type-AABB.md) обычно более точна для 3D-моделей. Сортировка на основе позиции вместо этого позволяет лучше контролировать порядок рисования при работе с [GPUParticles3D](type-GPUParticles3D.md) и [CPUParticles3D](type-CPUParticles3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-04381312542749"></a>

### `set_layer_mask(mask: int) → void`

[visual_instance_3d.cpp, строка 130](../source/scene/c2c3402c3f5252.html#f6)

Записывает значение свойства `layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878924675148ff"></a>

### `get_layer_mask() → int`

[visual_instance_3d.cpp, строка 135](../source/scene/c2c3402c3f5252.html#f7)

Возвращает значение свойства `layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-697a90b8353649"></a>

### `set_sorting_offset(offset: float) → void`

[visual_instance_3d.cpp, строка 157](../source/scene/c2c3402c3f5252.html#f10)

Записывает значение свойства `sorting_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-19185ca752ee17"></a>

### `get_sorting_offset() → float`

[visual_instance_3d.cpp, строка 162](../source/scene/c2c3402c3f5252.html#f11)

Возвращает значение свойства `sorting_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1dd394c046137"></a>

### `set_sorting_use_aabb_center(enabled: bool) → void`

[visual_instance_3d.cpp, строка 166](../source/scene/c2c3402c3f5252.html#f12)

Записывает значение свойства `sorting_use_aabb_center`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b680b131f2582a"></a>

### `is_sorting_use_aabb_center() → bool`

[visual_instance_3d.cpp, строка 171](../source/scene/c2c3402c3f5252.html#f13)

Возвращает значение свойства `sorting_use_aabb_center`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/visual_instance_3d.cpp](../source/scene/c2c3402c3f5252.html)
