# EditorSceneFormatImporterFBX2GLTF

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorSceneFormatImporter](type-EditorSceneFormatImporter.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/fbx/doc_classes/EditorSceneFormatImporterFBX2GLTF.xml)

Импортер для формата файла сцены `.fbx`.

Импортирует сцены Autodesk FBX 3D путем преобразования их в glTF 2.0 с помощью инструмента командной строки FBX2glTF.
Расположение двоичного файла FBX2glTF задается с помощью настройки редактора `EditorSettings.filesystem/import/fbx/fbx2gltf_path`.
Этот импортер используется только в том случае, если `ProjectSettings.filesystem/import/fbx2gltf/enabled` установлен на `true`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/fbx/editor/editor_scene_importer_fbx2gltf.cpp](../source/modules/ce98117e7dae71.html)
