# StandardMaterial3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [BaseMaterial3D](type-BaseMaterial3D.md) → [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StandardMaterial3D.xml)

Материал PBR (физически обоснованный рендеринг) для использования на 3D-объектах.

Свойства [StandardMaterial3D](type-StandardMaterial3D.md) унаследованы от [BaseMaterial3D](type-BaseMaterial3D.md). [StandardMaterial3D](type-StandardMaterial3D.md) использует отдельные текстуры для карт окклюзии окружающего пространства, шероховатости и металличности. Чтобы использовать одну карту ORM для всех 3 текстур, используйте вместо этого [ORMMaterial3D](type-ORMMaterial3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Standard Material 3D and ORM Material 3D](../manual/tutorials/3d/standard_material_3d.html)

## Реализация в исходниках

- [scene/resources/material.cpp](../source/scene/28012627e073e8.html)
- [scene/resources/material.h](../source/scene/b3450a0db2b898.html)
