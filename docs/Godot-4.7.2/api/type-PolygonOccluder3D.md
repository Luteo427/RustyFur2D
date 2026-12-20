# PolygonOccluder3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Occluder3D](type-Occluder3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PolygonOccluder3D.xml)

Плоская 2D-многоугольная форма для использования с отбраковкой окклюзии в [OccluderInstance3D](type-OccluderInstance3D.md).

[PolygonOccluder3D](type-PolygonOccluder3D.md) хранит форму многоугольника, которую может использовать система отсечения окклюзии движка. Когда в редакторе выбран [OccluderInstance3D](type-OccluderInstance3D.md) с [PolygonOccluder3D](type-PolygonOccluder3D.md), редактор появится в верхней части 3D-окна просмотра, чтобы вы могли добавлять/удалять точки. Все точки должны быть размещены на одной 2D-плоскости, что означает, что невозможно создать произвольные 3D-формы с помощью одного [PolygonOccluder3D](type-PolygonOccluder3D.md). Чтобы использовать произвольные 3D-формы в качестве окклюдеров, используйте вместо этого функцию запекания [ArrayOccluder3D](type-ArrayOccluder3D.md) или [OccluderInstance3D](type-OccluderInstance3D.md).
Инструкции по настройке отсечения окклюзии см. в документации [OccluderInstance3D](type-OccluderInstance3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Occlusion culling](../manual/tutorials/3d/occlusion_culling.html)

## Свойства

<a id="entry-dd66cfd567ea58"></a>

### `polygon`

Тип `PackedVector2Array` · Запись `set_polygon` · Чтение `get_polygon` · По умолчанию `PackedVector2Array()`

Полигон, который будет использоваться для отбраковки окклюзии. Полигон может быть выпуклым или вогнутым, но он должен иметь как можно меньше точек для максимальной производительности.
Полигон *неt* должен иметь пересекающихся линий. В противном случае триангуляция не будет выполнена (с выводом сообщения об ошибке).

## Дополнительные методы в дампе Windows

<a id="entry-53e37e21899886"></a>

### `set_polygon(polygon: PackedVector2Array) → void`

[occluder_instance_3d.cpp, строка 371](../source/scene/fbd06a457f7b1b.html#f35)

Записывает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-903384ed5b42fd"></a>

### `get_polygon() → PackedVector2Array`

[occluder_instance_3d.cpp, строка 376](../source/scene/fbd06a457f7b1b.html#f36)

Возвращает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/occluder_instance_3d.cpp](../source/scene/fbd06a457f7b1b.html)
