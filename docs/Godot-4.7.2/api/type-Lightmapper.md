# Lightmapper

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Lightmapper.xml)

Абстрактный класс, расширенный lightmappers, для использования в [LightmapGI](type-LightmapGI.md).

Этот класс должен быть расширен пользовательскими классами lightmapper. Lightmapper затем можно использовать с [LightmapGI](type-LightmapGI.md) для обеспечения быстрого запеченного глобального освещения в 3D.
Godot содержит встроенный lightmapper на основе GPU [LightmapperRD](type-LightmapperRD.md), который использует вычислительные шейдеры, но пользовательские lightmapper могут быть реализованы с помощью модулей C++.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Реализация в исходниках

- [scene/3d/lightmapper.cpp](../source/scene/17694908abacac.html)
