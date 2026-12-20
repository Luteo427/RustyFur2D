# PackedDataContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PackedDataContainer.xml)

Эффективно упаковывает и сериализует [Array](type-Array.md) или [Dictionary](type-Dictionary.md).

[PackedDataContainer](type-PackedDataContainer.md) можно использовать для эффективного хранения данных из нетипизированных контейнеров. Данные упаковываются в необработанные байты и могут быть сохранены в файл. Только [Array](type-Array.md) и [Dictionary](type-Dictionary.md) можно хранить таким образом.
Вы можете извлечь данные, итерируя по контейнеру, что будет работать так же, как и итерация по самим упакованным данным. Если упакованный контейнер — это [Dictionary](type-Dictionary.md), данные можно извлечь по именам ключей (только [String](type-String.md)/[StringName](type-StringName.md)).


```
var data = { "key": "value", "another_key": 123, "lock": Vector2() }
var packed = PackedDataContainer.new()
packed.pack(data)
ResourceSaver.save(packed, "packed_data.res")
```




```
var container = load("packed_data.res")
for key in container:
	prints(key, container[key])
```


Prints:


```
key value
lock (0, 0)
another_key 123
```


Вложенные контейнеры будут упакованы рекурсивно. При итерации они будут возвращены как [PackedDataContainerRef](type-PackedDataContainerRef.md).

**deprecated** Вместо этого используйте `@GlobalScope.var_to_bytes` или `FileAccess.store_var`. Чтобы включить сжатие данных, используйте `PackedByteArray.compress` или `FileAccess.open_compressed`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-0a9765c38059f7"></a>

### `pack(value: Variant) → int`

[packed_data_container.cpp, строка 321](../source/core/4c36bcfa5dd761.html#f10)

Перечисление результата `Error`

Упаковывает заданный контейнер в двоичное представление. `value` должно быть либо [Array](type-Array.md), либо [Dictionary](type-Dictionary.md), любой другой тип приведет к ошибке недопустимых данных.
**Примечание:** Последующие вызовы этого метода перезапишут существующие данные.

<a id="entry-5f2e8df81dbe9a"></a>

### `size() → int`

[packed_data_container.cpp, строка 48](../source/core/4c36bcfa5dd761.html#f1)

Модификаторы `const`

Возвращает размер упакованного контейнера (см. `Array.size` и `Dictionary.size`).

## Реализация в исходниках

- [core/io/packed_data_container.cpp](../source/core/4c36bcfa5dd761.html)
