# VisualShaderNodeOuterProduct

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeOuterProduct.xml)

Вычисляет внешнее произведение двух векторов в графе визуального шейдера.

`OuterProduct` обрабатывает первый параметр `c` как вектор-столбец (матрицу с одним столбцом), а второй параметр `r` как вектор-строку (матрицу с одной строкой) и выполняет линейное алгебраическое умножение матриц `c * r`, в результате чего получается матрица, количество строк которой равно количеству компонентов в `c`, а количество столбцов равно количеству компонентов в `r`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
