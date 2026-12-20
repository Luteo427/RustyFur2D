# WorldBoundaryShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/WorldBoundaryShape3D.xml)

Форма границы трехмерного мира (полупространства), используемая для физических столкновений.

Трехмерная форма границы мира, предназначенная для использования в физике. [WorldBoundaryShape3D](type-WorldBoundaryShape3D.md) работает как бесконечная плоскость, которая заставляет все физические тела оставаться над ней. Нормаль `plane` определяет, какое направление считается «выше», и в редакторе линия над плоскостью представляет это направление. Например, ее можно использовать для бесконечных плоских полов.
**Примечание:** Когда физический движок установлен на **Jolt Physics** в настройках проекта (`ProjectSettings.physics/3d/physics_engine`), [WorldBoundaryShape3D](type-WorldBoundaryShape3D.md) имеет конечный размер (центрированный в начале формы). Его можно настроить, изменив `ProjectSettings.physics/jolt_physics_3d/limits/world_boundary_shape_size`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-04c43360232c0f"></a>

### `plane`

Тип `Plane` · Запись `set_plane` · Чтение `get_plane` · По умолчанию `Plane(0, 1, 0, 0)`

[Plane](type-Plane.md), используемая [WorldBoundaryShape3D](type-WorldBoundaryShape3D.md) для столкновения.

## Дополнительные методы в дампе Windows

<a id="entry-318664194da390"></a>

### `set_plane(plane: Plane) → void`

[world_boundary_shape_3d.cpp, строка 118](../source/scene/afa5328b8fc90c.html#f3)

Записывает значение свойства `plane`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e15d8d1aacdd0c"></a>

### `get_plane() → Plane`

[world_boundary_shape_3d.cpp, строка 124](../source/scene/afa5328b8fc90c.html#f4)

Возвращает значение свойства `plane`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/world_boundary_shape_3d.cpp](../source/scene/afa5328b8fc90c.html)
- [scene/resources/3d/world_boundary_shape_3d.h](../source/scene/9dc61cd4987b02.html)
