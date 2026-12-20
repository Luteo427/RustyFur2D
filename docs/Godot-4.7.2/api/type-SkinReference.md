# SkinReference

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkinReference.xml)

Объект-держатель с подсчетом ссылок для скелетного RID, используемого в [RenderingServer](type-RenderingServer.md).

Внутренний объект, содержащий сопоставление из [Skin](type-Skin.md), используемый в контексте конкретного [MeshInstance3D](type-MeshInstance3D.md) для ссылки на [RID](type-RID.md) скелета в RenderingServer.
См. также `MeshInstance3D.get_skin_reference` и `RenderingServer.instance_attach_skeleton`.
Обратите внимание, что несмотря на схожее наименование, RID скелета, используемый в [RenderingServer](type-RenderingServer.md), не имеет прямого однозначного соответствия узлу [Skeleton3D](type-Skeleton3D.md).
В частности, узел [Skeleton3D](type-Skeleton3D.md) без дочерних элементов [MeshInstance3D](type-MeshInstance3D.md) может быть неизвестен [RenderingServer](type-RenderingServer.md).
С другой стороны, [Skeleton3D](type-Skeleton3D.md) с несколькими узлами [MeshInstance3D](type-MeshInstance3D.md), каждый из которых имеет различные объекты `MeshInstance3D.skin`, может иметь несколько экземпляров SkinReference (и, следовательно, несколько скелетных [RID](type-RID.md)).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-8fa51487cef1bd"></a>

### `get_skeleton() → RID`

[skeleton_3d.cpp, строка 54](../source/scene/15517aa247c8a9.html#f2)

Модификаторы `const`

Возвращает [RID](type-RID.md), принадлежащий данному SkinReference, возвращаемый `RenderingServer.skeleton_create`.

<a id="entry-8fc9401a7dd50c"></a>

### `get_skin() → Skin`

[skeleton_3d.cpp, строка 58](../source/scene/15517aa247c8a9.html#f3)

Модификаторы `const`

Возвращает [Skin](type-Skin.md), подключенный к этой SkinReference. В случае [MeshInstance3D](type-MeshInstance3D.md) без назначенного `MeshInstance3D.skin` это будет ссылаться на внутренний [Skin](type-Skin.md) по умолчанию, принадлежащий этому [MeshInstance3D](type-MeshInstance3D.md).
Обратите внимание, что один [Skin](type-Skin.md) может иметь более одного [SkinReference](type-SkinReference.md) в случае, если он используется сетками в нескольких узлах [Skeleton3D](type-Skeleton3D.md).

## Реализация в исходниках

- [scene/3d/skeleton_3d.cpp](../source/scene/15517aa247c8a9.html)
