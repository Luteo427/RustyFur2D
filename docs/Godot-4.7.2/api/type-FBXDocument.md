# FBXDocument

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GLTFDocument](type-GLTFDocument.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/fbx/doc_classes/FBXDocument.xml)

Обрабатывает документы FBX.

FBXDocument обрабатывает документы FBX. Он предоставляет методы для добавления данных из буферов или файлов, создания сцен и регистрации/отмены регистрации расширений документов.
При экспорте FBX из Blender используйте параметр «Шкала единиц FBX». Параметр «Шкала единиц FBX» устанавливает правильный коэффициент масштабирования и позволяет избежать ручной настройки при повторном импорте в Blender, например, через экспорт glTF.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/fbx/fbx_document.cpp](../source/modules/66915bd30945ff.html)
