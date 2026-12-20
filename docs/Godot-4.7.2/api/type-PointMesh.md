# PointMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PointMesh.xml)

Сетка с одноточечным примитивом.

[PointMesh](type-PointMesh.md) — это примитивная сетка, состоящая из одной точки. Вместо треугольников точки отображаются на экране как один прямоугольник постоянного размера. Они предназначены для использования с системами частиц, но также могут использоваться как экономичный способ рендеринга спрайтов в виде билбордов (например, в облаке точек).
Для отображения точечные сетки должны использоваться с материалом, имеющим размер точки. Размер точки можно получить в шейдере со встроенным параметром `POINT_SIZE` или в [BaseMaterial3D](type-BaseMaterial3D.md), установив свойства `BaseMaterial3D.use_point_size` и `BaseMaterial3D.point_size`.
**Примечание:** При использовании точечных сеток, свойства которые обычно влияют на вершины, будут игнорироваться, включая `BaseMaterial3D.billboard_mode`, `BaseMaterial3D.grow` и `BaseMaterial3D.cull_mode`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
