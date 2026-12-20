# MeshConvexDecompositionSettings

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MeshConvexDecompositionSettings.xml)

Параметры, которые следует использовать с операцией выпуклой декомпозиции [Mesh](type-Mesh.md).

Параметры, которые следует использовать с операцией выпуклой декомпозиции [Mesh](type-Mesh.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-e533e924f2adba"></a>

### `convex_hull_approximation`

Тип `bool` · Запись `set_convex_hull_approximation` · Чтение `get_convex_hull_approximation` · По умолчанию `true`

Если `true`, используется приближение для вычисления выпуклых оболочек.

<a id="entry-f0206529ffffc6"></a>

### `convex_hull_downsampling`

Тип `int` · Запись `set_convex_hull_downsampling` · Чтение `get_convex_hull_downsampling` · По умолчанию `4`

Управляет точностью процесса генерации выпуклой оболочки на этапе выбора плоскости отсечения. Диапазон от `1` до `16`.

<a id="entry-8d3d7c51f984a6"></a>

### `max_concavity`

Тип `float` · Запись `set_max_concavity` · Чтение `get_max_concavity` · По умолчанию `1.0`

Максимальная вогнутость. Диапазон от `0.0` до `1.0`.

<a id="entry-5b39e9ec4333f6"></a>

### `max_convex_hulls`

Тип `int` · Запись `set_max_convex_hulls` · Чтение `get_max_convex_hulls` · По умолчанию `1`

Максимальное количество выпуклых оболочек, которые можно получить в результате операции слияния.

<a id="entry-914fb67c336040"></a>

### `max_num_vertices_per_convex_hull`

Тип `int` · Запись `set_max_num_vertices_per_convex_hull` · Чтение `get_max_num_vertices_per_convex_hull` · По умолчанию `32`

Управляет максимальным числом треугольников на выпуклую оболочку. Диапазон от `4` до `1024`.

<a id="entry-0068785134fdb0"></a>

### `min_volume_per_convex_hull`

Тип `float` · Запись `set_min_volume_per_convex_hull` · Чтение `get_min_volume_per_convex_hull` · По умолчанию `0.0001`

Управляет адаптивной выборкой сгенерированных выпуклых оболочек. Диапазон от `0.0` до `0.01`.

<a id="entry-4f301d4582646f"></a>

### `mode`

Тип `int` · Запись `set_mode` · Чтение `get_mode` · Перечисление `MeshConvexDecompositionSettings.Mode` · По умолчанию `0`

Режим для приближенного выпуклого разложения.

<a id="entry-1bd350eed1baa9"></a>

### `normalize_mesh`

Тип `bool` · Запись `set_normalize_mesh` · Чтение `get_normalize_mesh` · По умолчанию `false`

Если `true`, нормализует сетку перед применением выпуклой декомпозиции.

<a id="entry-5a149c8855aa96"></a>

### `plane_downsampling`

Тип `int` · Запись `set_plane_downsampling` · Чтение `get_plane_downsampling` · По умолчанию `4`

Управляет степенью детализации поиска «лучшей» плоскости отсечения. Диапазон от `1` до `16`.

<a id="entry-09c334fa48e9c7"></a>

### `project_hull_vertices`

Тип `bool` · Запись `set_project_hull_vertices` · Чтение `get_project_hull_vertices` · По умолчанию `true`

Если `true`, проецирует выходные вершины выпуклой оболочки на исходную сетку источника для повышения точности результатов с плавающей точкой.

<a id="entry-e5c53d04619e8f"></a>

### `resolution`

Тип `int` · Запись `set_resolution` · Чтение `get_resolution` · По умолчанию `10000`

Максимальное количество вокселей, сгенерированных на этапе вокселизации.

<a id="entry-f506a35317cc55"></a>

### `revolution_axes_clipping_bias`

Тип `float` · Запись `set_revolution_axes_clipping_bias` · Чтение `get_revolution_axes_clipping_bias` · По умолчанию `0.05`

Управляет смещением в сторону отсечения по осям вращения. Диапазон от `0.0` до `1.0`.

<a id="entry-8d028d62d14149"></a>

### `symmetry_planes_clipping_bias`

Тип `float` · Запись `set_symmetry_planes_clipping_bias` · Чтение `get_symmetry_planes_clipping_bias` · По умолчанию `0.05`

Управляет смещением в сторону отсечения по плоскостям симметрии. Диапазон от `0.0` до `1.0`.

## Константы и перечисления

<a id="entry-eb503bcf9463fb"></a>

### `CONVEX_DECOMPOSITION_MODE_VOXEL`

Значение `0` · Перечисление `Mode`

Константа для приближенного выпуклого разложения на основе вокселей.

<a id="entry-239cb50bab8a81"></a>

### `CONVEX_DECOMPOSITION_MODE_TETRAHEDRON`

Значение `1` · Перечисление `Mode`

Константа для приближенного выпуклого разложения на основе тетраэдра.

## Дополнительные методы в дампе Windows

<a id="entry-34b071fe843d8e"></a>

### `set_max_concavity(max_concavity: float) → void`

[mesh.cpp, строка 44](../source/scene/e84616c8a1b4f2.html#f0)

Записывает значение свойства `max_concavity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea8cb87952fc5f"></a>

### `get_max_concavity() → float`

[mesh.cpp, строка 48](../source/scene/e84616c8a1b4f2.html#f1)

Возвращает значение свойства `max_concavity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6ba4272e795d0c"></a>

### `set_symmetry_planes_clipping_bias(symmetry_planes_clipping_bias: float) → void`

[mesh.cpp, строка 52](../source/scene/e84616c8a1b4f2.html#f2)

Записывает значение свойства `symmetry_planes_clipping_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-14de42b3da3a43"></a>

### `get_symmetry_planes_clipping_bias() → float`

[mesh.cpp, строка 56](../source/scene/e84616c8a1b4f2.html#f3)

Возвращает значение свойства `symmetry_planes_clipping_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-52fb174781e016"></a>

### `set_revolution_axes_clipping_bias(revolution_axes_clipping_bias: float) → void`

[mesh.cpp, строка 60](../source/scene/e84616c8a1b4f2.html#f4)

Записывает значение свойства `revolution_axes_clipping_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-95367885eddcdd"></a>

### `get_revolution_axes_clipping_bias() → float`

[mesh.cpp, строка 64](../source/scene/e84616c8a1b4f2.html#f5)

Возвращает значение свойства `revolution_axes_clipping_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d1b0eb522cf784"></a>

### `set_min_volume_per_convex_hull(min_volume_per_convex_hull: float) → void`

[mesh.cpp, строка 68](../source/scene/e84616c8a1b4f2.html#f6)

Записывает значение свойства `min_volume_per_convex_hull`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d758f24240540"></a>

### `get_min_volume_per_convex_hull() → float`

[mesh.cpp, строка 72](../source/scene/e84616c8a1b4f2.html#f7)

Возвращает значение свойства `min_volume_per_convex_hull`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5f7d7cabdcd760"></a>

### `set_resolution(min_volume_per_convex_hull: int) → void`

[mesh.cpp, строка 76](../source/scene/e84616c8a1b4f2.html#f8)

Записывает значение свойства `resolution`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-544a6c66176d21"></a>

### `get_resolution() → int`

[mesh.cpp, строка 80](../source/scene/e84616c8a1b4f2.html#f9)

Возвращает значение свойства `resolution`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba9853c3afc5f7"></a>

### `set_max_num_vertices_per_convex_hull(max_num_vertices_per_convex_hull: int) → void`

[mesh.cpp, строка 84](../source/scene/e84616c8a1b4f2.html#f10)

Записывает значение свойства `max_num_vertices_per_convex_hull`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3b47a741721140"></a>

### `get_max_num_vertices_per_convex_hull() → int`

[mesh.cpp, строка 88](../source/scene/e84616c8a1b4f2.html#f11)

Возвращает значение свойства `max_num_vertices_per_convex_hull`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ef92fc902a4f6d"></a>

### `set_plane_downsampling(plane_downsampling: int) → void`

[mesh.cpp, строка 92](../source/scene/e84616c8a1b4f2.html#f12)

Записывает значение свойства `plane_downsampling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7555494db27567"></a>

### `get_plane_downsampling() → int`

[mesh.cpp, строка 96](../source/scene/e84616c8a1b4f2.html#f13)

Возвращает значение свойства `plane_downsampling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5038febaf39c57"></a>

### `set_convex_hull_downsampling(convex_hull_downsampling: int) → void`

[mesh.cpp, строка 100](../source/scene/e84616c8a1b4f2.html#f14)

Записывает значение свойства `convex_hull_downsampling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b215d96b7f7548"></a>

### `get_convex_hull_downsampling() → int`

[mesh.cpp, строка 104](../source/scene/e84616c8a1b4f2.html#f15)

Возвращает значение свойства `convex_hull_downsampling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5bab83370a1089"></a>

### `set_normalize_mesh(normalize_mesh: bool) → void`

[mesh.cpp, строка 108](../source/scene/e84616c8a1b4f2.html#f16)

Записывает значение свойства `normalize_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55b8475a73c412"></a>

### `get_normalize_mesh() → bool`

[mesh.cpp, строка 112](../source/scene/e84616c8a1b4f2.html#f17)

Возвращает значение свойства `normalize_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ae21579a59a032"></a>

### `set_mode(mode: enum::MeshConvexDecompositionSettings.Mode) → void`

[mesh.cpp, строка 116](../source/scene/e84616c8a1b4f2.html#f18)

Записывает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-862632bd3a9cde"></a>

### `get_mode() → enum::MeshConvexDecompositionSettings.Mode`

[mesh.cpp, строка 120](../source/scene/e84616c8a1b4f2.html#f19)

Возвращает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a0a978669e9cd6"></a>

### `set_convex_hull_approximation(convex_hull_approximation: bool) → void`

[mesh.cpp, строка 124](../source/scene/e84616c8a1b4f2.html#f20)

Записывает значение свойства `convex_hull_approximation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-68b8d265da45c7"></a>

### `get_convex_hull_approximation() → bool`

[mesh.cpp, строка 128](../source/scene/e84616c8a1b4f2.html#f21)

Возвращает значение свойства `convex_hull_approximation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-167948a08dd49b"></a>

### `set_max_convex_hulls(max_convex_hulls: int) → void`

[mesh.cpp, строка 132](../source/scene/e84616c8a1b4f2.html#f22)

Записывает значение свойства `max_convex_hulls`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-57443b79d56959"></a>

### `get_max_convex_hulls() → int`

[mesh.cpp, строка 136](../source/scene/e84616c8a1b4f2.html#f23)

Возвращает значение свойства `max_convex_hulls`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2f9993545fca84"></a>

### `set_project_hull_vertices(project_hull_vertices: bool) → void`

[mesh.cpp, строка 140](../source/scene/e84616c8a1b4f2.html#f24)

Записывает значение свойства `project_hull_vertices`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e5e88e744d787e"></a>

### `get_project_hull_vertices() → bool`

[mesh.cpp, строка 144](../source/scene/e84616c8a1b4f2.html#f25)

Возвращает значение свойства `project_hull_vertices`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/mesh.cpp](../source/scene/e84616c8a1b4f2.html)
