# PackedDataContainerRef

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PackedDataContainerRef.xml)

Внутренний класс, используемый [PackedDataContainer](type-PackedDataContainer.md) для упаковки вложенных массивов и словарей.

При упаковке вложенных контейнеров с помощью [PackedDataContainer](type-PackedDataContainer.md) они рекурсивно упаковываются в [PackedDataContainerRef](type-PackedDataContainerRef.md) (применимо только к [Array](type-Array.md) и [Dictionary](type-Dictionary.md)). Их данные могут быть извлечены так же, как и из [PackedDataContainer](type-PackedDataContainer.md).


```
var packed = PackedDataContainer.new()
packed.pack([1, 2, 3, ["nested1", "nested2"], 4, 5, 6])

for element in packed:
	if element is PackedDataContainerRef:
		for subelement in element:
			print("::", subelement)
	else:
		print(element)
```


Prints:


```
1
2
3
::nested1
::nested2
4
5
6
```

**deprecated** Вместо этого используйте `@GlobalScope.var_to_bytes` или `FileAccess.store_var`. Чтобы включить сжатие данных, используйте `PackedByteArray.compress` или `FileAccess.open_compressed`.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-5f2e8df81dbe9a"></a>

### `size() → int`

[packed_data_container.cpp, строка 400](../source/core/4c36bcfa5dd761.html#f22)

Модификаторы `const`

Возвращает размер упакованного контейнера (см. `Array.size` и `Dictionary.size`).

## Реализация в исходниках

- [core/io/packed_data_container.cpp](../source/core/4c36bcfa5dd761.html)
