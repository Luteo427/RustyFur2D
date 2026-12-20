# HashingContext

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/HashingContext.xml)

Предоставляет функциональность для вычисления криптографических хешей по частям.

Класс HashingContext предоставляет интерфейс для вычисления криптографических хэшей в течение нескольких итераций. Полезно для вычисления хэшей больших файлов (чтобы вам не приходилось загружать их все в память), сетевых потоков и потоков данных в целом (чтобы вам не приходилось хранить буферы).
Перечисление `HashType` показывает поддерживаемые алгоритмы хэширования.



```gdscript
const CHUNK_SIZE = 1024

func hash_file(path):
	# Проверить, существует ли файл.
	if not FileAccess.file_exists(path):
		return
	# Запустить контекст SHA-256.
	var ctx = HashingContext.new()
	ctx.start(HashingContext.HASH_SHA256)
	# Открыть файл для хэширования.
	var file = FileAccess.open(path, FileAccess.READ)
	# Обновить контекст после прочтения каждого фрагмента.
	while file.get_position() < file.get_length():
		var remaining = file.get_length() - file.get_position()
		ctx.update(file.get_buffer(min(remaining, CHUNK_SIZE)))
	# Получить вычисленный хэш.
	var res = ctx.finish()
	# Вывести результат в виде шестнадцатеричной строки и массива.
	printt(res.hex_encode(), Array(res))
```




```csharp
public const int ChunkSize = 1024;

public void HashFile(string path)
{
	// Проверить, существует ли файл.
	if (!FileAccess.FileExists(path))
	{
		return;
	}
	// Запустить контекст SHA-256.
	var ctx = new HashingContext();
	ctx.Start(HashingContext.HashType.Sha256);
	// Открыть файл для хэширования.
	using var file = FileAccess.Open(path, FileAccess.ModeFlags.Read);
	// Обновить контекст после прочтения каждого фрагмента.
	while (file.GetPosition() < file.GetLength())
	{
		int remaining = (int)(file.GetLength() - file.GetPosition());
		ctx.Update(file.GetBuffer(Mathf.Min(remaining, ChunkSize)));
	}
	// Получить вычисленный хэш.
	byte[] res = ctx.Finish();
	// Вывести результат в виде шестнадцатеричной строки и массива.
	GD.PrintT(res.HexEncode(), (Variant)res);
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-d113d768ae6f82"></a>

### `finish() → PackedByteArray`

[hashing_context.cpp, строка 67](../source/core/006060b27d6e43.html#f2)

Закрывает текущий контекст и возвращает вычисленный хэш.

<a id="entry-39b31f8eb8ffd0"></a>

### `start(type: int) → int`

[hashing_context.cpp, строка 36](../source/core/006060b27d6e43.html#f0)

Перечисление результата `Error`

Аргумент `type` · Перечисление `HashingContext.HashType`

Запускает новое вычисление хэша указанного `type` (например, `HASH_SHA256` для запуска вычисления SHA-256).

<a id="entry-5de350d4179e3e"></a>

### `update(chunk: PackedByteArray) → int`

[hashing_context.cpp, строка 51](../source/core/006060b27d6e43.html#f1)

Перечисление результата `Error`

Обновляет вычисление с использованием указанного `chunk` данных.

## Константы и перечисления

<a id="entry-5305caeda6a001"></a>

### `HASH_MD5`

Значение `0` · Перечисление `HashType`

Алгоритм хэширования: MD5.

<a id="entry-7be0faaa7e8012"></a>

### `HASH_SHA1`

Значение `1` · Перечисление `HashType`

Алгоритм хэширования: SHA-1.

<a id="entry-6a1cb7729934eb"></a>

### `HASH_SHA256`

Значение `2` · Перечисление `HashType`

Алгоритм хэширования: SHA-256.

## Реализация в исходниках

- [core/crypto/hashing_context.cpp](../source/core/006060b27d6e43.html)
