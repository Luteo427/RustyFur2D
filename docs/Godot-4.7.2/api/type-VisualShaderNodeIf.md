# VisualShaderNodeIf

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeIf.xml)

Выводит трехмерный вектор на основе результата сравнения с плавающей точкой в графе визуального шейдера.

Этот узел визуального шейдера имеет шесть входных портов:
- Порт **1** и **2** предоставляют два числа с плавающей точкой `a` и `b`, которые будут сравниваться.
- Порт **3** — это допуск, который позволяет считать одинаковые числа с плавающей точкой равными.
- Порты **4**, **5** и **6** — это возможные выходы, возвращаемые, если `a == b`, `a > b` или `a < b` соответственно.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
