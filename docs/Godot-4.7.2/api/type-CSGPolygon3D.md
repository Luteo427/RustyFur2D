# CSGPolygon3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CSGPrimitive3D](type-CSGPrimitive3D.md) → [CSGShape3D](type-CSGShape3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGPolygon3D.xml)

Выдавливает 2D-многоугольник для создания 3D-сетки.

Массив 2D-точек выдавливается для быстрого и легкого создания различных 3D-сеток. См. также [CSGMesh3D](type-CSGMesh3D.md) для использования 3D-сеток в качестве узлов CSG.
**Примечание:** Узлы CSG предназначены для использования при прототипировании уровней. Создание узлов CSG требует значительных затрат ресурсов ЦП по сравнению с созданием [MeshInstance3D](type-MeshInstance3D.md) с [PrimitiveMesh](type-PrimitiveMesh.md). Перемещение узла CSG в пределах другого узла CSG также требует значительных затрат ресурсов ЦП, поэтому его следует избегать во время игры.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Свойства

<a id="entry-d550a7dbb4c59a"></a>

### `depth`

Тип `float` · Запись `set_depth` · Чтение `get_depth` · По умолчанию `1.0`

Если `mode` равен `MODE_DEPTH`, глубина выдавливания.

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

Материал для использования в результирующей сетке. UV сопоставляет верхнюю половину материала с выдавленной формой (U по длине выдавливаний и V вокруг контура `polygon`), нижнюю левую четверть с передней торцевой поверхностью, а нижнюю правую четверть с задней торцевой поверхностью.

<a id="entry-4f301d4582646f"></a>

### `mode`

Тип `int` · Запись `set_mode` · Чтение `get_mode` · Перечисление `CSGPolygon3D.Mode` · По умолчанию `0`

`mode`, используемый для выдавливания `polygon`.

<a id="entry-4d000ad175f083"></a>

### `path_continuous_u`

Тип `bool` · Запись `set_path_continuous_u` · Чтение `is_path_continuous_u`

Когда `mode` равен `MODE_PATH`, по умолчанию верхняя половина `material` растягивается по всей длине выдавленной формы. Если `false`, верхняя половина материала повторяется на каждом этапе выдавливания.

<a id="entry-ff968cbd7f8ae1"></a>

### `path_interval`

Тип `float` · Запись `set_path_interval` · Чтение `get_path_interval`

Если `mode` равен `MODE_PATH`, интервал пути или отношение точек пути к выдавливаниям (extrusions).

<a id="entry-6ecbf51e6fc5b9"></a>

### `path_interval_type`

Тип `int` · Запись `set_path_interval_type` · Чтение `get_path_interval_type` · Перечисление `CSGPolygon3D.PathIntervalType`

Если `mode` равен `MODE_PATH`, это определит, должен ли интервал быть рассчитан по расстоянию (`PATH_INTERVAL_DISTANCE`) или по дробям подразделения (`PATH_INTERVAL_SUBDIVIDE`).

<a id="entry-a54845eb117a3e"></a>

### `path_joined`

Тип `bool` · Запись `set_path_joined` · Чтение `is_path_joined`

Когда `mode` равен `MODE_PATH`, если `true`, концы пути соединяются путем добавления выдавливания между последней и первой точками пути.

<a id="entry-88bc4cba02d399"></a>

### `path_local`

Тип `bool` · Запись `set_path_local` · Чтение `is_path_local`

Когда `mode` равен `MODE_PATH`, если `true`, то в качестве начальной точки для выдавливания используется [Transform3D](type-Transform3D.md) из [CSGPolygon3D](type-CSGPolygon3D.md), а не [Transform3D](type-Transform3D.md) из `path_node`.

<a id="entry-523dc952671744"></a>

### `path_node`

Тип `NodePath` · Запись `set_path_node` · Чтение `get_path_node`

Если `mode` равен `MODE_PATH`, местоположение объекта [Path3D](type-Path3D.md), используемого для выдавливания `polygon`.

<a id="entry-1369a1395e3781"></a>

### `path_rotation`

Тип `int` · Запись `set_path_rotation` · Чтение `get_path_rotation` · Перечисление `CSGPolygon3D.PathRotation`

Если `mode` равен `MODE_PATH`, метод поворота траектории, используемый для поворота `polygon` при его выдавливании.

<a id="entry-169040a383e35d"></a>

### `path_rotation_accurate`

Тип `bool` · Запись `set_path_rotation_accurate` · Чтение `get_path_rotation_accurate`

Когда `mode` равен `MODE_PATH`, если `true`, многоугольник будет повернут в соответствии с правильной касательной пути в выбранных точках. Если `false`, используется приближение, точность которого уменьшается по мере уменьшения количества подразделений.

<a id="entry-e499bff50c452a"></a>

### `path_simplify_angle`

Тип `float` · Запись `set_path_simplify_angle` · Чтение `get_path_simplify_angle`

Если `mode` равен `MODE_PATH`, выдавливания, которые меньше этого угла, будут объединены вместе для уменьшения количества полигонов.

<a id="entry-c0e226fca6bb81"></a>

### `path_u_distance`

Тип `float` · Запись `set_path_u_distance` · Чтение `get_path_u_distance`

Когда `mode` равен `MODE_PATH`, это расстояние вдоль пути в метрах, координаты текстуры будут замощены. Если установлено значение 0, координаты текстуры будут точно соответствовать геометрии без замощения.

<a id="entry-dd66cfd567ea58"></a>

### `polygon`

Тип `PackedVector2Array` · Запись `set_polygon` · Чтение `get_polygon` · По умолчанию `PackedVector2Array(0, 0, 0, 1, 1, 1, 1, 0)`

Массив точек, определяющий выдавливаемый 2D-полигон. Это может быть выпуклый или вогнутый полигон с 3 или более точками. Полигон не должен *иметь* пересекающихся ребер. В противном случае триангуляция не будет выполнена, и сетка не будет создана.
**Примечание:** Если в `polygon` определены только 1 или 2 точки, сетка не будет создана.

<a id="entry-00d9ebf9230e24"></a>

### `smooth_faces`

Тип `bool` · Запись `set_smooth_faces` · Чтение `get_smooth_faces` · По умолчанию `false`

Если `true`, к выдавливаниям (extrusions) применяется плавное затенение.

<a id="entry-6e10727bf43d36"></a>

### `spin_degrees`

Тип `float` · Запись `set_spin_degrees` · Чтение `get_spin_degrees`

Если `mode` равен `MODE_SPIN`, общее число градусов, на которое поворачивается `polygon` при выдавливании.

<a id="entry-a6f7c6bdcb3f79"></a>

### `spin_sides`

Тип `int` · Запись `set_spin_sides` · Чтение `get_spin_sides`

Когда `mode` равен `MODE_SPIN`, количество выполненных экструзий.

## Константы и перечисления

<a id="entry-020d017bcdef15"></a>

### `MODE_DEPTH`

Значение `0` · Перечисление `Mode`

Форма `polygon` выдавливается вдоль отрицательной оси Z.

<a id="entry-d28dbd5b4602a8"></a>

### `MODE_SPIN`

Значение `1` · Перечисление `Mode`

Форма `polygon` выдавливается путем вращения вокруг оси Y.

<a id="entry-4f825c94f6c750"></a>

### `MODE_PATH`

Значение `2` · Перечисление `Mode`

Фигура `polygon` выдавливается вдоль [Path3D](type-Path3D.md), указанного в `path_node`.

<a id="entry-e30f5113429bf6"></a>

### `PATH_ROTATION_POLYGON`

Значение `0` · Перечисление `PathRotation`

Форма `polygon` не повернута.
**Примечание:** Требует, чтобы координаты Z траектории постоянно уменьшались для обеспечения жизнеспособных форм.

<a id="entry-1d5e76493d90fb"></a>

### `PATH_ROTATION_PATH`

Значение `1` · Перечисление `PathRotation`

Фигура `polygon` вращается вдоль пути, но не вращается вокруг оси пути.
**Примечание:** Требует, чтобы координаты Z пути постоянно уменьшались для обеспечения жизнеспособных форм.

<a id="entry-9e8c6f2a7304fa"></a>

### `PATH_ROTATION_PATH_FOLLOW`

Значение `2` · Перечисление `PathRotation`

Форма `polygon` следует траектории и ее вращениям вокруг оси траектории.

<a id="entry-f2d834cf026528"></a>

### `PATH_INTERVAL_DISTANCE`

Значение `0` · Перечисление `PathIntervalType`

Если `mode` установлен на `MODE_PATH`, `path_interval` будет определять расстояние в метрах, на которое будет выдавливаться каждый интервал пути.

<a id="entry-250246eba97c15"></a>

### `PATH_INTERVAL_SUBDIVIDE`

Значение `1` · Перечисление `PathIntervalType`

Если `mode` установлен на `MODE_PATH`, `path_interval` будет подразделять полигоны вдоль пути.

## Дополнительные методы в дампе Windows

<a id="entry-53e37e21899886"></a>

### `set_polygon(polygon: PackedVector2Array) → void`

[csg_shape.cpp, строка 2813](../source/modules/a81f2e3a53dfac.html#f131)

Записывает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-903384ed5b42fd"></a>

### `get_polygon() → PackedVector2Array`

[csg_shape.cpp, строка 2819](../source/modules/a81f2e3a53dfac.html#f132)

Возвращает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ce5fd3618a4293"></a>

### `set_mode(mode: enum::CSGPolygon3D.Mode) → void`

[csg_shape.cpp, строка 2823](../source/modules/a81f2e3a53dfac.html#f133)

Записывает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c6f96c42fb91dc"></a>

### `get_mode() → enum::CSGPolygon3D.Mode`

[csg_shape.cpp, строка 2830](../source/modules/a81f2e3a53dfac.html#f134)

Возвращает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cfb13ccb39a5ce"></a>

### `set_depth(depth: float) → void`

[csg_shape.cpp, строка 2834](../source/modules/a81f2e3a53dfac.html#f135)

Записывает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d897ae4e14dcba"></a>

### `get_depth() → float`

[csg_shape.cpp, строка 2841](../source/modules/a81f2e3a53dfac.html#f136)

Возвращает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-25a0e8e77b5036"></a>

### `set_spin_degrees(degrees: float) → void`

[csg_shape.cpp, строка 2864](../source/modules/a81f2e3a53dfac.html#f141)

Записывает значение свойства `spin_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d4ee6c50c97bb5"></a>

### `get_spin_degrees() → float`

[csg_shape.cpp, строка 2871](../source/modules/a81f2e3a53dfac.html#f142)

Возвращает значение свойства `spin_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ae20081e8b331d"></a>

### `set_spin_sides(spin_sides: int) → void`

[csg_shape.cpp, строка 2875](../source/modules/a81f2e3a53dfac.html#f143)

Записывает значение свойства `spin_sides`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-18f95da6af3e9e"></a>

### `get_spin_sides() → int`

[csg_shape.cpp, строка 2882](../source/modules/a81f2e3a53dfac.html#f144)

Возвращает значение свойства `spin_sides`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8ee1fad5e66998"></a>

### `set_path_node(path: NodePath) → void`

[csg_shape.cpp, строка 2886](../source/modules/a81f2e3a53dfac.html#f145)

Записывает значение свойства `path_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9d12308b57b599"></a>

### `get_path_node() → NodePath`

[csg_shape.cpp, строка 2892](../source/modules/a81f2e3a53dfac.html#f146)

Возвращает значение свойства `path_node`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-63bc59739f7e61"></a>

### `set_path_interval_type(interval_type: enum::CSGPolygon3D.PathIntervalType) → void`

[csg_shape.cpp, строка 2896](../source/modules/a81f2e3a53dfac.html#f147)

Записывает значение свойства `path_interval_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8937cc8a473a1b"></a>

### `get_path_interval_type() → enum::CSGPolygon3D.PathIntervalType`

[csg_shape.cpp, строка 2902](../source/modules/a81f2e3a53dfac.html#f148)

Возвращает значение свойства `path_interval_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3807763e5f53e5"></a>

### `set_path_interval(interval: float) → void`

[csg_shape.cpp, строка 2906](../source/modules/a81f2e3a53dfac.html#f149)

Записывает значение свойства `path_interval`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47dd16729d2fe7"></a>

### `get_path_interval() → float`

[csg_shape.cpp, строка 2912](../source/modules/a81f2e3a53dfac.html#f150)

Возвращает значение свойства `path_interval`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-de0095c1c2f5e4"></a>

### `set_path_simplify_angle(degrees: float) → void`

[csg_shape.cpp, строка 2916](../source/modules/a81f2e3a53dfac.html#f151)

Записывает значение свойства `path_simplify_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-69030f071cdc4b"></a>

### `get_path_simplify_angle() → float`

[csg_shape.cpp, строка 2922](../source/modules/a81f2e3a53dfac.html#f152)

Возвращает значение свойства `path_simplify_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f0c9cfd8c986c5"></a>

### `set_path_rotation(path_rotation: enum::CSGPolygon3D.PathRotation) → void`

[csg_shape.cpp, строка 2926](../source/modules/a81f2e3a53dfac.html#f153)

Записывает значение свойства `path_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bf1bf9864e7e99"></a>

### `get_path_rotation() → enum::CSGPolygon3D.PathRotation`

[csg_shape.cpp, строка 2932](../source/modules/a81f2e3a53dfac.html#f154)

Возвращает значение свойства `path_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-886e1727284e3d"></a>

### `set_path_rotation_accurate(enable: bool) → void`

[csg_shape.cpp, строка 2936](../source/modules/a81f2e3a53dfac.html#f155)

Записывает значение свойства `path_rotation_accurate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fd5148985f0f43"></a>

### `get_path_rotation_accurate() → bool`

[csg_shape.cpp, строка 2942](../source/modules/a81f2e3a53dfac.html#f156)

Возвращает значение свойства `path_rotation_accurate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5715c7c02ec91a"></a>

### `set_path_local(enable: bool) → void`

[csg_shape.cpp, строка 2946](../source/modules/a81f2e3a53dfac.html#f157)

Записывает значение свойства `path_local`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b31f13e4c755b9"></a>

### `is_path_local() → bool`

[csg_shape.cpp, строка 2952](../source/modules/a81f2e3a53dfac.html#f158)

Возвращает значение свойства `path_local`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f49296eff30758"></a>

### `set_path_continuous_u(enable: bool) → void`

[csg_shape.cpp, строка 2845](../source/modules/a81f2e3a53dfac.html#f137)

Записывает значение свойства `path_continuous_u`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94e82cbdd10b3d"></a>

### `is_path_continuous_u() → bool`

[csg_shape.cpp, строка 2850](../source/modules/a81f2e3a53dfac.html#f138)

Возвращает значение свойства `path_continuous_u`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53de294e780684"></a>

### `set_path_u_distance(distance: float) → void`

[csg_shape.cpp, строка 2854](../source/modules/a81f2e3a53dfac.html#f139)

Записывает значение свойства `path_u_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef683dd158b3cf"></a>

### `get_path_u_distance() → float`

[csg_shape.cpp, строка 2860](../source/modules/a81f2e3a53dfac.html#f140)

Возвращает значение свойства `path_u_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8b5e27f58a7a02"></a>

### `set_path_joined(enable: bool) → void`

[csg_shape.cpp, строка 2956](../source/modules/a81f2e3a53dfac.html#f159)

Записывает значение свойства `path_joined`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6b78b6ac89680a"></a>

### `is_path_joined() → bool`

[csg_shape.cpp, строка 2962](../source/modules/a81f2e3a53dfac.html#f160)

Возвращает значение свойства `path_joined`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[csg_shape.cpp, строка 2975](../source/modules/a81f2e3a53dfac.html#f163)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[csg_shape.cpp, строка 2980](../source/modules/a81f2e3a53dfac.html#f164)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-414c3f7534fce0"></a>

### `set_smooth_faces(smooth_faces: bool) → void`

[csg_shape.cpp, строка 2966](../source/modules/a81f2e3a53dfac.html#f161)

Записывает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-276906db353fc7"></a>

### `get_smooth_faces() → bool`

[csg_shape.cpp, строка 2971](../source/modules/a81f2e3a53dfac.html#f162)

Возвращает значение свойства `smooth_faces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)
