# VisualShaderNodeScreenUVToSDF

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeScreenUVToSDF.xml)

Функция преобразования UV-цвета экрана в SDF (поле знакового расстояния) для использования в графе визуального шейдера.

Переводится в `screen_uv_to_sdf(uv)` на языке шейдеров. Если порт UV не подключен, вместо него используется `SCREEN_UV`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_sdf_nodes.cpp](../source/modules/f05c702dcd30c5.html)
- [modules/visual_shader/vs_nodes/visual_shader_sdf_nodes.h](../source/modules/b2172bd00b0a4c.html)
