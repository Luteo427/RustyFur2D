# SplineIK3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ChainIK3D](type-ChainIK3D.md) → [IKModifier3D](type-IKModifier3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SplineIK3D.xml)

Модификатор [SkeletonModifier3D](type-SkeletonModifier3D.md) для выравнивания костей вдоль пути [Path3D](type-Path3D.md).

[SkeletonModifier3D](type-SkeletonModifier3D.md) для выравнивания костей вдоль [Path3D](type-Path3D.md). Плавность подгонки зависит от `Curve3D.bake_interval`.
Если вы хотите, чтобы [Path3D](type-Path3D.md) прикреплялся к определенной кости, рекомендуется разместить [ModifierBoneTarget3D](type-ModifierBoneTarget3D.md) перед [SplineIK3D](type-SplineIK3D.md) в списке [SkeletonModifier3D](type-SkeletonModifier3D.md) (дочерние элементы [Skeleton3D](type-Skeleton3D.md)), а затем разместить [Path3D](type-Path3D.md) в качестве дочернего элемента [ModifierBoneTarget3D](type-ModifierBoneTarget3D.md).
Скручивание кости определяется на основе `Curve3D.get_point_tilt`.
Если корневой сустав кости и начальная точка [Curve3D](type-Curve3D.md) разделены, предполагается, что между ними существует линейный отрезок. Это означает, что вектор, направленный к начальной точке [Curve3D](type-Curve3D.md), имеет приоритет над кратчайшей точкой пересечения вдоль [Curve3D](type-Curve3D.md).
Если длина конечного костного сустава превышает длину пути, он изгибается как можно ближе к конечной точке [Curve3D](type-Curve3D.md).
**Примечание:** Все методы в этом классе принимают параметр `index`. Этот параметр указывает, какую запись списка настроек возвращать, если IK имеет несколько записей (например, `settings/<index>/root_bone_name`).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-4c180ecb3296c1"></a>

### `get_path_3d(index: int) → NodePath`

[spline_ik_3d.cpp, строка 135](../source/scene/22ad34c409d038.html#f6)

Модификаторы `const`

Возвращает путь узла объекта [Path3D](type-Path3D.md), описывающего путь.

<a id="entry-e7d0e43ae06dc6"></a>

### `get_tilt_fade_in(index: int) → int`

[spline_ik_3d.cpp, строка 156](../source/scene/22ad34c409d038.html#f10)

Модификаторы `const`

Возвращает метод интерполяции наклона, используемый между корневой костью и начальной точкой [Curve3D](type-Curve3D.md), когда они находятся на некотором расстоянии друг от друга. См. также `set_tilt_fade_in`.

<a id="entry-a35716e07e6a41"></a>

### `get_tilt_fade_out(index: int) → int`

[spline_ik_3d.cpp, строка 166](../source/scene/22ad34c409d038.html#f12)

Модификаторы `const`

Возвращает метод интерполяции наклона, используемый между конечной костью и конечной точкой [Curve3D](type-Curve3D.md), когда они находятся на некотором расстоянии друг от друга. См. также `set_tilt_fade_out`.

<a id="entry-92aa1b74c50c41"></a>

### `is_tilt_enabled(index: int) → bool`

[spline_ik_3d.cpp, строка 146](../source/scene/22ad34c409d038.html#f8)

Модификаторы `const`

Возвращает значение, если свойство наклона объекта [Curve3D](type-Curve3D.md) влияет на скручивание кости.

<a id="entry-6b5a4cfccbe054"></a>

### `set_path_3d(index: int, path_3d: NodePath) → void`

[spline_ik_3d.cpp, строка 125](../source/scene/22ad34c409d038.html#f5)

Задает путь к узлу [Path3D](type-Path3D.md), описывающему путь.

<a id="entry-ce84133977bfc0"></a>

### `set_tilt_enabled(index: int, enabled: bool) → void`

[spline_ik_3d.cpp, строка 140](../source/scene/22ad34c409d038.html#f7)

Определяет, должно ли свойство наклона объекта [Curve3D](type-Curve3D.md) влиять на скручивание кости.

<a id="entry-de2ddd5be5f1a7"></a>

### `set_tilt_fade_in(index: int, size: int) → void`

[spline_ik_3d.cpp, строка 151](../source/scene/22ad34c409d038.html#f9)

Если `size` больше `0`, наклон интерполируется между `size` начальными костями от начальной точки [Curve3D](type-Curve3D.md), когда они находятся на расстоянии друг от друга.
Если `size` равно `0`, наклоны между головкой корневой кости и начальной точкой [Curve3D](type-Curve3D.md) объединяются с наклоном начальной точки [Curve3D](type-Curve3D.md).
Если `size` меньше `0`, наклоны между корневой костью и начальной точкой [Curve3D](type-Curve3D.md) равны `0.0`.

<a id="entry-e2f6dcaee799f9"></a>

### `set_tilt_fade_out(index: int, size: int) → void`

[spline_ik_3d.cpp, строка 161](../source/scene/22ad34c409d038.html#f11)

Если `size` больше `0`, наклон интерполируется между `size` конечными костями от конечной точки [Curve3D](type-Curve3D.md), когда они находятся на расстоянии друг от друга.
Если `size` равно `0`, наклоны между хвостовой частью конечной кости и конечной точкой [Curve3D](type-Curve3D.md) объединяются с наклоном конечной точки [Curve3D](type-Curve3D.md).
Если `size` меньше `0`, наклоны между конечной костью и конечной точкой [Curve3D](type-Curve3D.md) равны `0.0`.

## Свойства

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек.

## Реализация в исходниках

- [scene/3d/spline_ik_3d.cpp](../source/scene/22ad34c409d038.html)
- [scene/3d/spline_ik_3d.h](../source/scene/03cade48a8ea8d.html)
