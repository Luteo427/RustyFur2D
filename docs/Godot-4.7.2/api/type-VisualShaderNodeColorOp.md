# VisualShaderNodeColorOp

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeColorOp.xml)

Оператор [Color](type-Color.md), который будет использоваться в графе визуального шейдера.

Применяет `operator` к двум цветовым входам.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-670c8602490522"></a>

### `operator`

Тип `int` · Запись `set_operator` · Чтение `get_operator` · Перечисление `VisualShaderNodeColorOp.Operator` · По умолчанию `0`

Оператор, применяемый к входным данным.

## Константы и перечисления

<a id="entry-2e7acd148e02e6"></a>

### `OP_SCREEN`

Значение `0` · Перечисление `Operator`

Создайте эффект экрана с помощью следующей формулы:


```
result = vec3(1.0) - (vec3(1.0) - a) * (vec3(1.0) - b);
```

<a id="entry-20f3a6efac163d"></a>

### `OP_DIFFERENCE`

Значение `1` · Перечисление `Operator`

Создайте эффект разницы с помощью следующей формулы:


```
result = abs(a - b);
```

<a id="entry-6dc16b4966905f"></a>

### `OP_DARKEN`

Значение `2` · Перечисление `Operator`

Создайте эффект затемнения с помощью следующей формулы:


```
result = min(a, b);
```

<a id="entry-6b62895541e76c"></a>

### `OP_LIGHTEN`

Значение `3` · Перечисление `Operator`

Создайте эффект осветления с помощью следующей формулы:


```
result = max(a, b);
```

<a id="entry-2fcf56c8dbae7f"></a>

### `OP_OVERLAY`

Значение `4` · Перечисление `Operator`

Создайте эффект наложения с помощью следующей формулы:


```
for (int i = 0; i < 3; i++) {
	float base = a[i];
	float blend = b[i];
	if (base < 0.5) {
		result[i] = 2.0 * base * blend;
	} else {
		result[i] = 1.0 - 2.0 * (1.0 - blend) * (1.0 - base);
	}
}
```

<a id="entry-52499df6ebc127"></a>

### `OP_DODGE`

Значение `5` · Перечисление `Operator`

Создайте эффект уклонения с помощью следующей формулы:


```
result = a / (vec3(1.0) - b);
```

<a id="entry-99e0de3b63f6c8"></a>

### `OP_BURN`

Значение `6` · Перечисление `Operator`

Создайте эффект горения с помощью следующей формулы:


```
result = vec3(1.0) - (vec3(1.0) - a) / b;
```

<a id="entry-128ea92f6446d1"></a>

### `OP_SOFT_LIGHT`

Значение `7` · Перечисление `Operator`

Создайте эффект мягкого света с помощью следующей формулы:


```
for (int i = 0; i < 3; i++) {
	float base = a[i];
	float blend = b[i];
	if (base < 0.5) {
		result[i] = base * (blend + 0.5);
	} else {
		result[i] = 1.0 - (1.0 - base) * (1.0 - (blend - 0.5));
	}
}
```

<a id="entry-5ad91c6f2396c0"></a>

### `OP_HARD_LIGHT`

Значение `8` · Перечисление `Operator`

Создайте эффект жесткого света с помощью следующей формулы:


```
for (int i = 0; i < 3; i++) {
	float base = a[i];
	float blend = b[i];
	if (base < 0.5) {
		result[i] = base * (2.0 * blend);
	} else {
		result[i] = 1.0 - (1.0 - base) * (1.0 - 2.0 * (blend - 0.5));
	}
}
```

<a id="entry-c5bfb4e769f01a"></a>

### `OP_MAX`

Значение `9` · Перечисление `Operator`

Представляет размер перечисления `Operator`.

## Дополнительные методы в дампе Windows

<a id="entry-51d93d9849b587"></a>

### `set_operator(op: enum::VisualShaderNodeColorOp.Operator) → void`

[visual_shader_nodes.cpp, строка 2473](../source/modules/da1c5bf4357422.html#f327)

Записывает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9ac84b6c3cd746"></a>

### `get_operator() → enum::VisualShaderNodeColorOp.Operator`

[visual_shader_nodes.cpp, строка 2513](../source/modules/da1c5bf4357422.html#f328)

Возвращает значение свойства `operator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
