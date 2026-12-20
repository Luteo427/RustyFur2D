# VoxelGIData

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VoxelGIData.xml)

Содержит запеченные данные глобального освещения вокселей для использования в узле [VoxelGI](type-VoxelGI.md).

[VoxelGIData](type-VoxelGIData.md) содержит запеченное глобальное освещение вокселей для использования в узле [VoxelGI](type-VoxelGI.md). [VoxelGIData](type-VoxelGIData.md) также предлагает несколько свойств для настройки окончательного вида глобального освещения. Эти свойства можно настроить во время выполнения без повторного запекания узла [VoxelGI](type-VoxelGI.md).
**Примечание:** Чтобы предотвратить слишком большой рост текстовых файлов сцен (`.tscn`) и замедление загрузки и сохранения, всегда сохраняйте [VoxelGIData](type-VoxelGIData.md) во внешнем двоичном файле ресурсов (`.res`) вместо того, чтобы встраивать его в сцену. Это можно сделать, щелкнув стрелку раскрывающегося списка рядом с ресурсом [VoxelGIData](type-VoxelGIData.md), выбрав **Изменить**, щелкнув значок дискеты в верхней части Инспектора, а затем выбрав **Сохранить как...**.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-d6d1277d1d0d93"></a>

### `allocate(to_cell_xform: Transform3D, aabb: AABB, octree_size: Vector3, octree_cells: PackedByteArray, data_cells: PackedByteArray, distance_field: PackedByteArray, level_counts: PackedInt32Array) → void`

[voxel_gi.cpp, строка 96](../source/scene/83b85cc2f3f0ec.html#f2)

Инициализирует объект [VoxelGIData](type-VoxelGIData.md) указанными данными. `octree_cells` должен быть кратным 32. `octree_cells` должен быть вдвое больше размера `data_cells`. Выделенные данные можно будет получить позже, используя различные методы получения данных.

<a id="entry-c2aa2f9eaf059d"></a>

### `get_bounds() → AABB`

[voxel_gi.cpp, строка 103](../source/scene/83b85cc2f3f0ec.html#f3)

Модификаторы `const`

Возвращает границы запеченных данных вокселя как [AABB](type-AABB.md), которые должны соответствовать `VoxelGI.size` после запекания (который содержит только размер как [Vector3](type-Vector3.md)).
**Примечание:** Если размер был изменен без запекания данных VoxelGI, то значение `get_bounds` и `VoxelGI.size` не будут совпадать.

<a id="entry-766de4ba6e1db8"></a>

### `get_data_cells() → PackedByteArray`

[voxel_gi.cpp, строка 115](../source/scene/83b85cc2f3f0ec.html#f6)

Модификаторы `const`

Возвращает данные запеченных ячеек для этого объекта [VoxelGIData](type-VoxelGIData.md).

<a id="entry-af857ab6b559d1"></a>

### `get_level_counts() → PackedInt32Array`

[voxel_gi.cpp, строка 123](../source/scene/83b85cc2f3f0ec.html#f8)

Модификаторы `const`

Возвращает количество запеченных уровней для этого [VoxelGIData](type-VoxelGIData.md).

<a id="entry-dcd6f56047ddaa"></a>

### `get_octree_cells() → PackedByteArray`

[voxel_gi.cpp, строка 111](../source/scene/83b85cc2f3f0ec.html#f5)

Модификаторы `const`

Возвращает данные ячеек октодерева, полученные методом запекания, для этого [VoxelGIData](type-VoxelGIData.md).

<a id="entry-a54f8f7ed0f259"></a>

### `get_octree_size() → Vector3`

[voxel_gi.cpp, строка 107](../source/scene/83b85cc2f3f0ec.html#f4)

Модификаторы `const`

Возвращает размер запеченного октодерева для этого [VoxelGIData](type-VoxelGIData.md), который соответствует количеству подразделений на ось. Это можно увидеть в редакторе, наведя курсор на кнопку **Bake VoxelGI** в верхней части окна просмотра 3D-редактора, когда выбран узел [VoxelGI](type-VoxelGI.md), и посмотрев на поле **Subdivisions** во всплывающей подсказке.

<a id="entry-aa1b991e3a9cc0"></a>

### `get_to_cell_xform() → Transform3D`

[voxel_gi.cpp, строка 127](../source/scene/83b85cc2f3f0ec.html#f9)

Модификаторы `const`

Возвращает преобразование запеченной ячейки для этого объекта [VoxelGIData](type-VoxelGIData.md).

## Свойства

<a id="entry-bf3ddc69057ab7"></a>

### `bias`

Тип `float` · Запись `set_bias` · Чтение `get_bias` · По умолчанию `1.5`

Нормальное смещение для использования при непрямом освещении и отражениях. Более высокие значения уменьшают самоотражения, видимые в негрубых материалах, за счет более заметной утечки света и более плоского непрямого освещения. Чтобы отдать приоритет скрытию самоотражения над качеством освещения, установите `bias` на `0.0` и `normal_bias` на значение между `1.0` и `2.0`.

<a id="entry-a8f682e3fa02e7"></a>

### `dynamic_range`

Тип `float` · Запись `set_dynamic_range` · Чтение `get_dynamic_range` · По умолчанию `2.0`

Динамический диапазон для использования (`1.0` представляет собой низкую динамическую яркость сцены). Более высокие значения могут использоваться для обеспечения более яркого непрямого освещения за счет более заметных цветных полос в темных областях (как при непрямом освещении, так и при отражениях). Чтобы избежать цветных полос, рекомендуется использовать наименьшее значение, которое не приводит к отсечению видимого света.

<a id="entry-714144ecbefc80"></a>

### `energy`

Тип `float` · Запись `set_energy` · Чтение `get_energy` · По умолчанию `1.0`

Энергия непрямого освещения и отражений, создаваемых узлом [VoxelGI](type-VoxelGI.md). Более высокие значения приводят к более яркому непрямому освещению. Если непрямое освещение выглядит слишком плоским, попробуйте уменьшить `propagation` и одновременно увеличить `energy`. См. также `use_two_bounces`, который влияет на эффективную яркость непрямого освещения.

<a id="entry-55740d8f02ccdc"></a>

### `interior`

Тип `bool` · Запись `set_interior` · Чтение `is_interior` · По умолчанию `false`

Если `true`, освещение [Environment](type-Environment.md) игнорируется узлом [VoxelGI](type-VoxelGI.md). Если `false`, освещение [Environment](type-Environment.md) учитывается узлом [VoxelGI](type-VoxelGI.md). Освещение [Environment](type-Environment.md) обновляется в режиме реального времени, что означает, что его можно изменить без повторного запекания узла [VoxelGI](type-VoxelGI.md).

<a id="entry-3c011412a42c93"></a>

### `normal_bias`

Тип `float` · Запись `set_normal_bias` · Чтение `get_normal_bias` · По умолчанию `0.0`

Нормальное смещение для использования при непрямом освещении и отражениях. Более высокие значения уменьшают самоотражения, видимые в негрубых материалах, за счет более заметной утечки света и более плоского непрямого освещения. См. также `bias`. Чтобы отдать приоритет скрытию самоотражения над качеством освещения, установите `bias` на `0.0` и `normal_bias` на значение между `1.0` и `2.0`.

<a id="entry-6a78cd579b1db3"></a>

### `propagation`

Тип `float` · Запись `set_propagation` · Чтение `get_propagation` · По умолчанию `0.5`

Множитель, используемый при отражении света от поверхности. Более высокие значения приводят к более яркому непрямому освещению. Если непрямое освещение выглядит слишком плоским, попробуйте уменьшить `propagation` и одновременно увеличить `energy`. См. также `use_two_bounces`, который влияет на эффективную яркость непрямого освещения.

<a id="entry-74d87b18a748c1"></a>

### `use_two_bounces`

Тип `bool` · Запись `set_use_two_bounces` · Чтение `is_using_two_bounces` · По умолчанию `true`

Если `true`, выполняет два отражения непрямого освещения вместо одного. Это делает непрямое освещение более естественным и ярким при небольших затратах производительности. Второе отражение также видно в отражениях. Если сцена выглядит слишком яркой после включения `use_two_bounces`, отрегулируйте `propagation` и `energy`.

## Дополнительные методы в дампе Windows

<a id="entry-aa81626ff3914e"></a>

### `set_dynamic_range(dynamic_range: float) → void`

[voxel_gi.cpp, строка 131](../source/scene/83b85cc2f3f0ec.html#f10)

Записывает значение свойства `dynamic_range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94911175ad0457"></a>

### `get_dynamic_range() → float`

[voxel_gi.cpp, строка 136](../source/scene/83b85cc2f3f0ec.html#f11)

Возвращает значение свойства `dynamic_range`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f56dd08289840f"></a>

### `set_energy(energy: float) → void`

[voxel_gi.cpp, строка 149](../source/scene/83b85cc2f3f0ec.html#f14)

Записывает значение свойства `energy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-db93488ccf55fe"></a>

### `get_energy() → float`

[voxel_gi.cpp, строка 154](../source/scene/83b85cc2f3f0ec.html#f15)

Возвращает значение свойства `energy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8a03222aaedbb"></a>

### `set_bias(bias: float) → void`

[voxel_gi.cpp, строка 158](../source/scene/83b85cc2f3f0ec.html#f16)

Записывает значение свойства `bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1efdbfa16428f4"></a>

### `get_bias() → float`

[voxel_gi.cpp, строка 163](../source/scene/83b85cc2f3f0ec.html#f17)

Возвращает значение свойства `bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2d8f9ae60de420"></a>

### `set_normal_bias(bias: float) → void`

[voxel_gi.cpp, строка 167](../source/scene/83b85cc2f3f0ec.html#f18)

Записывает значение свойства `normal_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aab4a373275477"></a>

### `get_normal_bias() → float`

[voxel_gi.cpp, строка 172](../source/scene/83b85cc2f3f0ec.html#f19)

Возвращает значение свойства `normal_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6a86edfc646760"></a>

### `set_propagation(propagation: float) → void`

[voxel_gi.cpp, строка 140](../source/scene/83b85cc2f3f0ec.html#f12)

Записывает значение свойства `propagation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d49eab28137f1"></a>

### `get_propagation() → float`

[voxel_gi.cpp, строка 145](../source/scene/83b85cc2f3f0ec.html#f13)

Возвращает значение свойства `propagation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-534c4e8f5755da"></a>

### `set_interior(interior: bool) → void`

[voxel_gi.cpp, строка 176](../source/scene/83b85cc2f3f0ec.html#f20)

Записывает значение свойства `interior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-68bb0149cb39b0"></a>

### `is_interior() → bool`

[voxel_gi.cpp, строка 181](../source/scene/83b85cc2f3f0ec.html#f21)

Возвращает значение свойства `interior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9278b785338b0d"></a>

### `set_use_two_bounces(enable: bool) → void`

[voxel_gi.cpp, строка 185](../source/scene/83b85cc2f3f0ec.html#f22)

Записывает значение свойства `use_two_bounces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-31e89be16ae667"></a>

### `is_using_two_bounces() → bool`

[voxel_gi.cpp, строка 190](../source/scene/83b85cc2f3f0ec.html#f23)

Возвращает значение свойства `use_two_bounces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/voxel_gi.cpp](../source/scene/83b85cc2f3f0ec.html)
