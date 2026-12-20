# EditorSceneFormatImporterBlend

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorSceneFormatImporter](type-EditorSceneFormatImporter.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/EditorSceneFormatImporterBlend.xml)

Импортер для формата файла сцены Blender `.blend`.

Импортирует сцены Blender в формате файла `.blend` через конвейер импорта 3D glTF 2.0. Этот импортер требует, чтобы Blender был установлен пользователем, чтобы его можно было использовать для экспорта сцены как glTF 2.0.
Расположение двоичного файла Blender задается с помощью настройки `EditorSettings.filesystem/import/blender/blender_path`.
Этот импортер используется только в том случае, если включен параметр `ProjectSettings.filesystem/import/blender/enabled`, в противном случае файлы `.blend`, присутствующие в папке проекта, не импортируются.
Импорт Blend требует Blender 3.0.
Внутри EditorSceneFormatImporterBlend использует режим Blender glTF «Использовать оригинал» для ссылки на внешние текстуры.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/gltf/editor/editor_scene_importer_blend.cpp](../source/modules/1746e84f6159c0.html)
