# OpenXRSpatialComponentPlaneAlignmentList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialComponentPlaneAlignmentList.xml)

Объект для хранения данных о результатах выравнивания плоскости запроса.

Объект для хранения данных о результатах выравнивания плоскости запроса при вызове метода `OpenXRSpatialEntityExtension.query_snapshot`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4183f8454625da"></a>

### `get_plane_alignment(index: int) → int`

[openxr_spatial_plane_tracking.cpp, строка 168](../source/modules/11a343b979f6b4.html#f11)

Модификаторы `const`

Перечисление результата `OpenXRSpatialComponentPlaneAlignmentList.PlaneAlignment`

Возвращает выравнивание плоскости для родительского объекта по этому `index`.

## Константы и перечисления

<a id="entry-6e203c88802230"></a>

### `PLANE_ALIGNMENT_HORIZONTAL_UPWARD`

Значение `0` · Перечисление `PlaneAlignment`

Плоскость обращена вверх.

<a id="entry-c78718b5d540ea"></a>

### `PLANE_ALIGNMENT_HORIZONTAL_DOWNWARD`

Значение `1` · Перечисление `PlaneAlignment`

Плоскость обращена вниз.

<a id="entry-4f2985760164b5"></a>

### `PLANE_ALIGNMENT_VERTICAL`

Значение `2` · Перечисление `PlaneAlignment`

Плоскость выровнена вертикально.

<a id="entry-7c36c20eca5b40"></a>

### `PLANE_ALIGNMENT_ARBITRARY`

Значение `3` · Перечисление `PlaneAlignment`

Плоскость имеет произвольное выравнивание.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_plane_tracking.cpp](../source/modules/11a343b979f6b4.html)
