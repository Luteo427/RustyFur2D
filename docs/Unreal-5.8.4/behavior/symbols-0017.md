# Записи 16001–17000

[По модулям](README.md) · [Предыдущий том](symbols-0016.md) · [Следующий том](symbols-0018.md)

<a id="sym-16001"></a>

## HashLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 134 · method

```
HashLengthGreaterThan(this RedisHashKey<TName, TValue> key, long length)
```

AST · строки 134–135

```
135 Результат выражения — Condition.HashLengthGreaterThan(key.Inner, length)
```

<a id="sym-16002"></a>

## HashLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 138 · method

```
HashLengthLessThan(this RedisHashKey<TName, TValue> key, long length)
```

AST · строки 138–139

```
139 Результат выражения — Condition.HashLengthLessThan(key.Inner, length)
```

<a id="sym-16003"></a>

## HashNotExists

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 142 · method

```
HashNotExists(this RedisHashKey<TRecord> key, Expression<Func<TRecord, TValue>> selector)
```

AST · строки 142–146

```
144 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
145 Возвращает Condition.HashNotExists(key.Inner, memberExpression.Member.Name)
```

<a id="sym-16004"></a>

## HashNotExists

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 149 · method

```
HashNotExists(this RedisHashKey<TName, TValue> key, TName name)
```

AST · строки 149–150

```
150 Результат выражения — Condition.HashNotExists(key.Inner, RedisSerializer.Serialize(name))
```

<a id="sym-16005"></a>

## HashNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 153 · method

```
HashNotEqual(this RedisHashKey<TRecord> key, Expression<Func<TRecord, TValue>> selector, TValue value)
```

AST · строки 153–157

```
155 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
156 Возвращает Condition.HashNotEqual(key.Inner, memberExpression.Member.Name, RedisSerializer.Serialize(value))
```

<a id="sym-16006"></a>

## HashNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 160 · method

```
HashNotEqual(this RedisHashKey<TName, TValue> key, TName name, TValue value)
```

AST · строки 160–161

```
161 Результат выражения — Condition.HashNotEqual(key.Inner, RedisSerializer.Serialize(name), RedisSerializer.Serialize(value))
```

<a id="sym-16007"></a>

## HashDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 168 · method

```
HashDecrementAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, Expression<Func<TRecord, long>> selector, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 168–172

```
170 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
171 Возвращает target.HashDecrementAsync(key.Inner, memberExpression.Member.Name, value, flags)
```

<a id="sym-16008"></a>

## HashDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 175 · method

```
HashDecrementAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, Expression<Func<TRecord, double>> selector, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 175–179

```
177 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
178 Возвращает target.HashDecrementAsync(key.Inner, memberExpression.Member.Name, value, flags)
```

<a id="sym-16009"></a>

## HashDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 182 · method

```
HashDecrementAsync(this IDatabaseAsync target, RedisHashKey<TName, long> key, TName name, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 182–185

```
184 Возвращает target.HashDecrementAsync(key.Inner, RedisSerializer.Serialize<TName>(name), value, flags)
```

<a id="sym-16010"></a>

## HashDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 188 · method

```
HashDecrementAsync(this IDatabaseAsync target, RedisHashKey<TName, double> key, TName name, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 188–191

```
190 Возвращает target.HashDecrementAsync(key.Inner, RedisSerializer.Serialize<TName>(name), value, flags)
```

<a id="sym-16011"></a>

## HashDeleteAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 198 · method

```
HashDeleteAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, Expression<Func<TRecord, double>> selector, CommandFlags flags = CommandFlags.None)
```

AST · строки 198–202

```
200 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
201 Возвращает target.HashDeleteAsync(key.Inner, memberExpression.Member.Name, flags)
```

<a id="sym-16012"></a>

## HashDeleteAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 205 · method

```
HashDeleteAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, TName name, CommandFlags flags = CommandFlags.None)
```

AST · строки 205–208

```
207 Возвращает target.HashDeleteAsync(key.Inner, RedisSerializer.Serialize(name), flags)
```

<a id="sym-16013"></a>

## HashDeleteAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 211 · method

```
HashDeleteAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, TName[] names, CommandFlags flags = CommandFlags.None)
```

AST · строки 211–214

```
213 Возвращает target.HashDeleteAsync(key.Inner, RedisSerializer.Serialize(names), flags)
```

<a id="sym-16014"></a>

## HashExistsAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 221 · method

```
HashExistsAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, TName name, CommandFlags flags = CommandFlags.None)
```

AST · строки 221–224

```
223 Возвращает target.HashExistsAsync(key.Inner, RedisSerializer.Serialize(name), flags)
```

<a id="sym-16015"></a>

## HashGetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 260 · method

```
HashGetAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, Expression<Func<TRecord, TValue>> selector, CommandFlags flags = CommandFlags.None)
```

AST · строки 260–264

```
262 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
263 Возвращает target.HashGetAsync(key.Inner, memberExpression.Member.Name, flags).DeserializeAsync<TValue>()
```

<a id="sym-16016"></a>

## HashGetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 267 · method

```
HashGetAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, TName name, CommandFlags flags = CommandFlags.None)
```

AST · строки 267–270

```
269 Возвращает target.HashGetAsync(key.Inner, RedisSerializer.Serialize(name), flags).DeserializeAsync<TValue>()
```

<a id="sym-16017"></a>

## HashGetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 273 · method

```
HashGetAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, TName[] names, CommandFlags flags = CommandFlags.None)
```

AST · строки 273–276

```
275 Возвращает target.HashGetAsync(key.Inner, RedisSerializer.Serialize(names), flags).DeserializeAsync<TValue>()
```

<a id="sym-16018"></a>

## HashGetAllAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 283 · method

```
HashGetAllAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 283–287

```
285 Объявляет — HashEntry[] entries = await target.HashGetAllAsync(key.Inner, flags);
286 Возвращает Array.ConvertAll(entries, x => new HashEntry<TName, TValue>(RedisSerializer.Deserialize<TName>(x.Name)!, RedisSerializer.Deserialize<TValue>(x.Value)!))
```

<a id="sym-16019"></a>

## HashIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 310 · method

```
HashIncrementAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, Expression<Func<TRecord, long>> selector, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 310–314

```
312 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
313 Возвращает target.HashIncrementAsync(key.Inner, memberExpression.Member.Name, value, flags)
```

<a id="sym-16020"></a>

## HashIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 317 · method

```
HashIncrementAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, Expression<Func<TRecord, double>> selector, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 317–321

```
319 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
320 Возвращает target.HashIncrementAsync(key.Inner, memberExpression.Member.Name, value, flags)
```

<a id="sym-16021"></a>

## HashIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 324 · method

```
HashIncrementAsync(this IDatabaseAsync target, RedisHashKey<TName, long> key, TName name, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 324–327

```
326 Возвращает target.HashIncrementAsync(key.Inner, RedisSerializer.Serialize<TName>(name), value, flags)
```

<a id="sym-16022"></a>

## HashIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 330 · method

```
HashIncrementAsync(this IDatabaseAsync target, RedisHashKey<TName, double> key, TName name, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 330–333

```
332 Возвращает target.HashIncrementAsync(key.Inner, RedisSerializer.Serialize<TName>(name), value, flags)
```

<a id="sym-16023"></a>

## HashKeysAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 340 · method

```
HashKeysAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 340–343

```
342 Возвращает target.HashKeysAsync(key.Inner, flags).DeserializeAsync<TName>()
```

<a id="sym-16024"></a>

## HashLengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 350 · method

```
HashLengthAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 350–353

```
352 Возвращает target.HashLengthAsync(key, flags)
```

<a id="sym-16025"></a>

## HashScanAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 360 · method

```
HashScanAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, RedisValue pattern, int pageSize = 250, long cursor = 0, int pageOffset = 0, CommandFlags flags = CommandFlags.None)
```

AST · строки 360–366

```
362 Перебор — await foreach (HashEntry entry in target.HashScanAsync(key.Inner, pattern, pageSize, cursor, pageOffset, flags))
364   Передаёт управление итератору — yield return new HashEntry<TName, TValue>(RedisSerializer.Deserialize<TName>(entry.Name), RedisSerializer.Deserialize<TValue>(entry.Value));
```

<a id="sym-16026"></a>

## HashRecordInfo

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 380 · method

```
HashRecordInfo()
```

Границы Ctags · строки 380–389

```
382 Объявляет — List<HashPropertyInfo<T>> properties = [];
383 Перебор — foreach (PropertyInfo propertyInfo in typeof(T).GetProperties(BindingFlags.Public | BindingFlags.Instance))
385   Вызывает properties.Add(new HashPropertyInfo<T>(propertyInfo))
387 Записывает в Properties значение properties
388 Записывает в PropertiesByName значение properties.ToDictionary(x => x.Name, x => x)
```

<a id="sym-16027"></a>

## SetProperty

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 391 · method

```
SetProperty(T record, RedisValue name, RedisValue value)
```

AST · строки 391–404

```
393 Объявляет — string? nameStr = (string?)name;
394 Если nameStr != null
396   Объявляет — HashPropertyInfo<T>? propertyInfo;
397   Если PropertiesByName.TryGetValue(nameStr, out propertyInfo)
399     Вызывает propertyInfo.SetValue(record, value)
400     Возвращает true
403 Возвращает false
```

<a id="sym-16028"></a>

## HashPropertyInfo

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 407 · method

```
HashPropertyInfo(string Name, Func<T, RedisValue> GetValue, Action<T, RedisValue> SetValue)
```

AST · строки 407–416

```
410 Инициализирует — : this( propertyInfo.Name, record => RedisSerializer.Serialize(propertyInfo.GetValue(record), propertyInfo.PropertyType), (record, value) => propertyInfo.SetValue(record, RedisSerializer.Deserialize(value, propertyInfo.PropertyType)) )
415 Пустое тело функции.
```

<a id="sym-16029"></a>

## HashSetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 419 · method

```
HashSetAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, Expression<Func<TRecord, TValue>> selector, TValue value, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 419–423

```
421 Объявляет — MemberExpression memberExpression = (selector.Body as MemberExpression) ?? throw new InvalidOperationException("Expression must be a property accessor");
422 Возвращает target.HashSetAsync(key.Inner, memberExpression.Member.Name, RedisSerializer.Serialize(value), when, flags)
```

<a id="sym-16030"></a>

## HashSetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 426 · method

```
HashSetAsync(this IDatabaseAsync target, RedisHashKey<TRecord> key, TRecord value, CommandFlags flags = CommandFlags.None)
```

AST · строки 426–438

```
428 Объявляет — HashRecordInfo<TRecord> recordInfo = HashRecordInfo<TRecord>.Instance;
430 Объявляет — HashEntry[] entries = new HashEntry[recordInfo.Properties.Count];
431 Цикл — for (int idx = 0; idx < recordInfo.Properties.Count; idx++)
433   Объявляет — HashPropertyInfo<TRecord> property = recordInfo.Properties[idx];
434   Записывает в entries[idx] значение new HashEntry(property.Name, property.GetValue(value))
437 Возвращает target.HashSetAsync(key.Inner, entries, flags)
```

<a id="sym-16031"></a>

## HashSetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 441 · method

```
HashSetAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, TName name, TValue value, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 441–444

```
443 Возвращает target.HashSetAsync(key.Inner, RedisSerializer.Serialize(name), RedisSerializer.Serialize(value), when, flags)
```

<a id="sym-16032"></a>

## HashSetAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 447 · method

```
HashSetAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, IEnumerable<HashEntry<TName, TValue>> entries, CommandFlags flags = CommandFlags.None)
```

AST · строки 447–450

```
449 Возвращает target.HashSetAsync(key.Inner, [.. entries.Select(x => (HashEntry)x)], flags)
```

<a id="sym-16033"></a>

## HashValuesAsync

Source/Programs/Shared/EpicGames.Redis/RedisHashKey.cs, строка 457 · method

```
HashValuesAsync(this IDatabaseAsync target, RedisHashKey<TName, TValue> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 457–460

```
459 Возвращает target.HashValuesAsync(key.Inner, flags).DeserializeAsync<TValue>()
```

<a id="sym-16034"></a>

## RedisList

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 13 · method

```
RedisList(IDatabaseAsync Database, RedisListKey<TElement> Key)
```

Комментарий исходника

```
<summary>
Represents a typed Redis list with a given key
</summary>
```

<a id="sym-16035"></a>

## ListIndexEqual

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 23 · method

```
ListIndexEqual(this RedisList<TElement> target, long index, TElement value)
```

AST · строки 23–24

```
24 Результат выражения — target.Key.ListIndexEqual(index, value)
```

<a id="sym-16036"></a>

## ListIndexExists

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 27 · method

```
ListIndexExists(this RedisList<TElement> target, long index)
```

AST · строки 27–28

```
28 Результат выражения — target.Key.ListIndexExists(index)
```

<a id="sym-16037"></a>

## ListIndexNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 31 · method

```
ListIndexNotEqual(this RedisList<TElement> target, long index, TElement value)
```

AST · строки 31–32

```
32 Результат выражения — target.Key.ListIndexNotEqual(index, value)
```

<a id="sym-16038"></a>

## ListIndexNotExists

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 35 · method

```
ListIndexNotExists(this RedisList<TElement> target, long index)
```

AST · строки 35–36

```
36 Результат выражения — target.Key.ListIndexNotExists(index)
```

<a id="sym-16039"></a>

## ListLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 39 · method

```
ListLengthEqual(this RedisList<TElement> target, long length)
```

AST · строки 39–40

```
40 Результат выражения — target.Key.ListLengthEqual(length)
```

<a id="sym-16040"></a>

## ListLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 43 · method

```
ListLengthGreaterThan(this RedisList<TElement> target, long length)
```

AST · строки 43–44

```
44 Результат выражения — target.Key.ListLengthGreaterThan(length)
```

<a id="sym-16041"></a>

## ListLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 47 · method

```
ListLengthLessThan(this RedisList<TElement> target, long length)
```

AST · строки 47–48

```
48 Результат выражения — target.Key.ListLengthLessThan(length)
```

<a id="sym-16042"></a>

## GetByIndexAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 55 · method

```
GetByIndexAsync(this RedisList<TElement> target, long index, CommandFlags flags = CommandFlags.None)
```

AST · строки 55–56

```
56 Результат выражения — target.Database.ListGetByIndexAsync(target.Key, index, flags)
```

<a id="sym-16043"></a>

## InsertAfterAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 63 · method

```
InsertAfterAsync(this RedisList<TElement> target, TElement pivot, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 63–64

```
64 Результат выражения — target.Database.ListInsertAfterAsync(target.Key, pivot, item, flags)
```

<a id="sym-16044"></a>

## InsertBeforeAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 71 · method

```
InsertBeforeAsync(this RedisList<TElement> target, TElement pivot, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 71–72

```
72 Результат выражения — target.Database.ListInsertBeforeAsync(target.Key, pivot, item, flags)
```

<a id="sym-16045"></a>

## LeftPopAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 79 · method

```
LeftPopAsync(this RedisList<TElement> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 79–80

```
80 Результат выражения — target.Database.ListLeftPopAsync(target.Key, flags)
```

<a id="sym-16046"></a>

## LeftPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 87 · method

```
LeftPushAsync(this RedisList<TElement> target, TElement item, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 87–88

```
88 Результат выражения — target.Database.ListLeftPushAsync(target.Key, item, when, flags)
```

<a id="sym-16047"></a>

## LeftPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 91 · method

```
LeftPushAsync(this RedisList<TElement> target, TElement[] values, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 91–92

```
92 Результат выражения — target.Database.ListLeftPushAsync(target.Key, values, when, flags)
```

<a id="sym-16048"></a>

## LengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 99 · method

```
LengthAsync(this RedisList<TElement> target)
```

AST · строки 99–100

```
100 Результат выражения — target.Database.ListLengthAsync(target.Key)
```

<a id="sym-16049"></a>

## RangeAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 107 · method

```
RangeAsync(this RedisList<TElement> target, long start = 0, long stop = -1, CommandFlags flags = CommandFlags.None)
```

AST · строки 107–108

```
108 Результат выражения — target.Database.ListRangeAsync(target.Key, start, stop, flags)
```

<a id="sym-16050"></a>

## RemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 115 · method

```
RemoveAsync(this RedisList<TElement> target, TElement value, long count = 0L, CommandFlags flags = CommandFlags.None)
```

AST · строки 115–116

```
116 Результат выражения — target.Database.ListRemoveAsync(target.Key, value, count, flags)
```

<a id="sym-16051"></a>

## RightPopAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 123 · method

```
RightPopAsync(this RedisList<TElement> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 123–124

```
124 Результат выражения — target.Database.ListRightPopAsync(target.Key, flags)
```

<a id="sym-16052"></a>

## RightPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 131 · method

```
RightPushAsync(this RedisList<TElement> target, TElement item, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 131–132

```
132 Результат выражения — target.Database.ListRightPushAsync(target.Key, item, when, flags)
```

<a id="sym-16053"></a>

## RightPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 135 · method

```
RightPushAsync(this RedisList<TElement> target, IEnumerable<TElement> values, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 135–136

```
136 Результат выражения — target.Database.ListRightPushAsync(target.Key, values, when, flags)
```

<a id="sym-16054"></a>

## SetByIndexAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 143 · method

```
SetByIndexAsync(this RedisList<TElement> target, long index, TElement value, CommandFlags flags = CommandFlags.None)
```

AST · строки 143–144

```
144 Результат выражения — target.Database.ListSetByIndexAsync(target.Key, index, value, flags)
```

<a id="sym-16055"></a>

## TrimAsync

Source/Programs/Shared/EpicGames.Redis/RedisList.cs, строка 151 · method

```
TrimAsync(this RedisList<TElement> target, long start, long stop, CommandFlags flags = CommandFlags.None)
```

AST · строки 151–152

```
152 Результат выражения — target.Database.ListTrimAsync(target.Key, start, stop, flags)
```

<a id="sym-16056"></a>

## RedisListKey

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 14 · method

```
RedisListKey(RedisKey Inner)
```

Границы Ctags с фрагментами · строки 14–21

```
20 Вложенное определение — public static implicit operator RedisListKey<TElement>(string key) => new(new RedisKey(key));
```

<a id="sym-16057"></a>

## ListIndexEqual

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 31 · method

```
ListIndexEqual(this RedisListKey<TElement> key, long index, TElement value)
```

AST · строки 31–32

```
32 Результат выражения — Condition.ListIndexEqual(key.Inner, index, RedisSerializer.Serialize(value))
```

<a id="sym-16058"></a>

## ListIndexExists

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 35 · method

```
ListIndexExists(this RedisListKey<TElement> key, long index)
```

AST · строки 35–36

```
36 Результат выражения — Condition.ListIndexExists(key.Inner, index)
```

<a id="sym-16059"></a>

## ListIndexNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 39 · method

```
ListIndexNotEqual(this RedisListKey<TElement> key, long index, TElement value)
```

AST · строки 39–40

```
40 Результат выражения — Condition.ListIndexNotEqual(key.Inner, index, RedisSerializer.Serialize(value))
```

<a id="sym-16060"></a>

## ListIndexNotExists

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 43 · method

```
ListIndexNotExists(this RedisListKey<TElement> key, long index)
```

AST · строки 43–44

```
44 Результат выражения — Condition.ListIndexNotExists(key.Inner, index)
```

<a id="sym-16061"></a>

## ListLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 47 · method

```
ListLengthEqual(this RedisListKey<TElement> key, long length)
```

AST · строки 47–48

```
48 Результат выражения — Condition.ListLengthEqual(key.Inner, length)
```

<a id="sym-16062"></a>

## ListLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 51 · method

```
ListLengthGreaterThan(this RedisListKey<TElement> key, long length)
```

AST · строки 51–52

```
52 Результат выражения — Condition.ListLengthGreaterThan(key.Inner, length)
```

<a id="sym-16063"></a>

## ListLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 55 · method

```
ListLengthLessThan(this RedisListKey<TElement> key, long length)
```

AST · строки 55–56

```
56 Результат выражения — Condition.ListLengthLessThan(key.Inner, length)
```

<a id="sym-16064"></a>

## ListGetByIndexAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 63 · method

```
ListGetByIndexAsync(this IDatabaseAsync target, RedisListKey<TElement> key, long index, CommandFlags flags = CommandFlags.None)
```

AST · строки 63–66

```
65 Возвращает target.ListGetByIndexAsync(key.Inner, index, flags).DeserializeAsync<TElement>()
```

<a id="sym-16065"></a>

## ListInsertAfterAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 73 · method

```
ListInsertAfterAsync(this IDatabaseAsync target, RedisListKey<TElement> key, TElement pivot, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 73–76

```
75 Возвращает target.ListInsertAfterAsync(key.Inner, RedisSerializer.Serialize(pivot), RedisSerializer.Serialize(item), flags)
```

<a id="sym-16066"></a>

## ListInsertBeforeAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 83 · method

```
ListInsertBeforeAsync(this IDatabaseAsync target, RedisListKey<TElement> key, TElement pivot, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 83–88

```
85 Объявляет — RedisValue pivotValue = RedisSerializer.Serialize(pivot);
86 Объявляет — RedisValue itemValue = RedisSerializer.Serialize(item);
87 Возвращает target.ListInsertBeforeAsync(key.Inner, pivotValue, itemValue, flags)
```

<a id="sym-16067"></a>

## ListLeftPopAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 95 · method

```
ListLeftPopAsync(this IDatabaseAsync target, RedisListKey<TElement> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 95–98

```
97 Возвращает target.ListLeftPopAsync(key.Inner, flags).DeserializeAsync<TElement>()
```

<a id="sym-16068"></a>

## ListLeftPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 105 · method

```
ListLeftPushAsync(this IDatabaseAsync target, RedisListKey<TElement> key, TElement item, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 105–108

```
107 Возвращает target.ListLeftPushAsync(key.Inner, RedisSerializer.Serialize(item), when, flags)
```

<a id="sym-16069"></a>

## ListLeftPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 111 · method

```
ListLeftPushAsync(this IDatabaseAsync target, RedisListKey<TElement> key, TElement[] values, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 111–114

```
113 Возвращает target.ListLeftPushAsync(key.Inner, RedisSerializer.Serialize(values), when, flags)
```

<a id="sym-16070"></a>

## ListLengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 121 · method

```
ListLengthAsync(this IDatabaseAsync target, RedisListKey<TElement> key)
```

AST · строки 121–124

```
123 Возвращает target.ListLengthAsync(key.Inner)
```

<a id="sym-16071"></a>

## ListRangeAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 131 · method

```
ListRangeAsync(this IDatabaseAsync target, RedisListKey<TElement> key, long start = 0, long stop = -1, CommandFlags flags = CommandFlags.None)
```

AST · строки 131–134

```
133 Возвращает target.ListRangeAsync(key.Inner, start, stop, flags).DeserializeAsync<TElement>()
```

<a id="sym-16072"></a>

## ListRemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 141 · method

```
ListRemoveAsync(this IDatabaseAsync target, RedisListKey<TElement> key, TElement value, long count = 0L, CommandFlags flags = CommandFlags.None)
```

AST · строки 141–144

```
143 Возвращает target.ListRemoveAsync(key.Inner, RedisSerializer.Serialize(value), count, flags)
```

<a id="sym-16073"></a>

## ListRightPopAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 151 · method

```
ListRightPopAsync(this IDatabaseAsync target, RedisListKey<TElement> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 151–154

```
153 Возвращает target.ListRightPopAsync(key.Inner, flags).DeserializeAsync<TElement>()
```

<a id="sym-16074"></a>

## ListRightPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 161 · method

```
ListRightPushAsync(this IDatabaseAsync target, RedisListKey<TElement> key, TElement item, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 161–164

```
163 Возвращает target.ListRightPushAsync(key.Inner, RedisSerializer.Serialize(item), when, flags)
```

<a id="sym-16075"></a>

## ListRightPushAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 167 · method

```
ListRightPushAsync(this IDatabaseAsync target, RedisListKey<TElement> key, IEnumerable<TElement> values, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 167–170

```
169 Возвращает target.ListRightPushAsync(key.Inner, RedisSerializer.Serialize(values), when, flags)
```

<a id="sym-16076"></a>

## ListSetByIndexAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 177 · method

```
ListSetByIndexAsync(this IDatabaseAsync target, RedisListKey<TElement> key, long index, TElement value, CommandFlags flags = CommandFlags.None)
```

AST · строки 177–180

```
179 Возвращает target.ListSetByIndexAsync(key.Inner, index, RedisSerializer.Serialize(value), flags)
```

<a id="sym-16077"></a>

## ListTrimAsync

Source/Programs/Shared/EpicGames.Redis/RedisListKey.cs, строка 187 · method

```
ListTrimAsync(this IDatabaseAsync target, RedisListKey<TElement> key, long start, long stop, CommandFlags flags = CommandFlags.None)
```

AST · строки 187–190

```
189 Возвращает target.ListTrimAsync(key.Inner, start, stop, flags)
```

<a id="sym-16078"></a>

## RedisConverterAttribute

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 34 · method

```
RedisConverterAttribute(Type converterType)
```

Границы Ctags · строки 34–37

```
36 Записывает в ConverterType значение converterType
```

<a id="sym-16079"></a>

## ToRedisValue

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 50 · method

```
ToRedisValue(T value)
```

Комментарий исходника

```
<summary>
Serailize an object to a RedisValue
</summary>
<param name="value"></param>
<returns></returns>
```

<a id="sym-16080"></a>

## FromRedisValue

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 57 · method

```
FromRedisValue(RedisValue value)
```

Комментарий исходника

```
<summary>
Deserialize an object from a RedisValue
</summary>
<param name="value"></param>
<returns></returns>
```

<a id="sym-16081"></a>

## ToRedisValue

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 67 · method

```
ToRedisValue(T value)
```

AST · строки 67–70

```
69 Возвращает CbSerializer.Serialize(value).GetView()
```

<a id="sym-16082"></a>

## FromRedisValue

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 73 · method

```
FromRedisValue(RedisValue value)
```

AST · строки 73–76

```
75 Возвращает CbSerializer.Deserialize<T>(new CbField((byte[])value!))
```

<a id="sym-16083"></a>

## ToRedisValue

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 87 · method

```
ToRedisValue(T value)
```

AST · строки 87–90

```
89 Возвращает JsonSerializer.Serialize(value, s_options)
```

<a id="sym-16084"></a>

## FromRedisValue

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 93 · method

```
FromRedisValue(RedisValue value)
```

AST · строки 93–96

```
95 Возвращает JsonSerializer.Deserialize<T>((string?)value ?? String.Empty, s_options) ?? throw new FormatException("Expected non-null value")
```

<a id="sym-16085"></a>

## RedisStringConverter

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 108 · method

```
RedisStringConverter(TypeConverter typeConverter)
```

Границы Ctags · строки 108–111

```
110 Записывает в _typeConverter значение typeConverter
```

<a id="sym-16086"></a>

## RedisUtf8StringConverter

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 121 · method

```
RedisUtf8StringConverter(TypeConverter typeConverter)
```

Границы Ctags · строки 121–124

```
123 Записывает в _typeConverter значение typeConverter
```

<a id="sym-16087"></a>

## RedisNativeConverter

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 135 · method

```
RedisNativeConverter(Func<RedisValue, T> fromRedisValueFunc, Func<T, RedisValue> toRedisValueFunc)
```

Границы Ctags · строки 135–139

```
137 Записывает в _fromRedisValueFunc значение fromRedisValueFunc
138 Записывает в _toRedisValueFunc значение toRedisValueFunc
```

<a id="sym-16088"></a>

## CreateNativeConverterLookup

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 147 · method

```
CreateNativeConverterLookup()
```

AST · строки 147–169

```
149 Объявляет — KeyValuePair<Type, object>[] converters = [ CreateNativeConverter<RedisValue>(x => x, x => x), CreateNativeConverter(x => (bool)x, x => x), CreateNativeConverter(x => (int)x, x => x), CreateNativeConverter(x => (int?)x, x => x), CreateNativeConverter(x => (uint)x, x => x), CreateNativeConverter(x => (uint?)x, x => x), CreateNativeConverter(x => (long)x, x => x), CreateNativeConverter(x => (long?)x, x => x), CreateNativeConverter(x => (ulong)x, x => x), CreateNativeConverter(x => (ulong?)x, x => x), CreateNativeConverter(x => (double)x, x => x), CreateNativeConverter(x => (double?)x, x => x), CreateNativeConverter(x => (ReadOnlyMemory<byte>)x, x => x), CreateNativeConverter(x => (byte[])x!, x => x), CreateNativeConverter(x => (string)x!, x => x), CreateNativeConverter(x => new DateTime((long)x, DateTimeKind.Utc), x => x.ToUniversalTime().Ticks) ];
168 Возвращает new Dictionary<Type, object>(converters)
```

<a id="sym-16089"></a>

## CreateNativeConverter

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 171 · method

```
CreateNativeConverter(Func<RedisValue, T> fromRedisValueFunc, Func<T, RedisValue> toRedisValueFunc)
```

AST · строки 171–174

```
173 Возвращает new KeyValuePair<Type, object>(typeof(T), new RedisNativeConverter<T>(fromRedisValueFunc, toRedisValueFunc))
```

<a id="sym-16090"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 206 · method

```
CreateConverter()
```

AST · строки 206–274

```
208 Объявляет — Type type = typeof(T);
211 Под блокировкой — lock (s_typeToConverterType)
213   Если s_typeToConverterType.TryGetValue(type, out Type? converterType)
215     Возвращает (IRedisConverter<T>)Activator.CreateInstance(converterType)!
220 Объявляет — RedisConverterAttribute? attribute = type.GetCustomAttribute<RedisConverterAttribute>();
221 Если attribute != null
223   Объявляет — Type converterType = attribute.ConverterType;
224   Если converterType.IsGenericTypeDefinition
226     Записывает в converterType значение converterType.MakeGenericType(type)
228   Возвращает (IRedisConverter<T>)Activator.CreateInstance(converterType)!
232 Объявляет — object? nativeConverter;
233 Если s_nativeConverters.TryGetValue(typeof(T), out nativeConverter)
235   Возвращает (IRedisConverter<T>)nativeConverter
239 Если type.IsAssignableTo(typeof(IMessage))
241   Объявляет — Type converterType = typeof(RedisProtobufConverter<>).MakeGenericType(type);
242   Возвращает (IRedisConverter<T>)Activator.CreateInstance(converterType)!
246 Объявляет — ProtoContractAttribute? protoAttribute = type.GetCustomAttribute<ProtoContractAttribute>();
247 Если protoAttribute != null
249   Возвращает new RedisProtobufNetConverter<T>()
253 Объявляет — TypeConverter? converter = TypeDescriptor.GetConverter(type);
254 Если converter != null
256   Если converter.CanConvertFrom(typeof(Utf8String)) && converter.CanConvertTo(typeof(Utf8String))
258     Возвращает new RedisUtf8StringConverter<T>(converter)
260   Если converter.CanConvertFrom(typeof(string)) && converter.CanConvertTo(typeof(string))
262     Возвращает new RedisStringConverter<T>(converter)
267 Если type.IsClass
269   Возвращает new RedisClassConverter<T>()
273 Выбрасывает исключение — throw new Exception($"Unable to find Redis converter for {type.Name}");
```

<a id="sym-16091"></a>

## GetConverter

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 290 · method

```
GetConverter()
```

AST · строки 290–293

```
292 Возвращает CachedConverter<T>.Converter
```

<a id="sym-16092"></a>

## GetObjectConverter

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 300 · method

```
GetObjectConverter(Type type)
```

AST · строки 300–308

```
302 Объявляет — IRedisConverter<object>? converter;
303 Если !s_typeToObjectConverter.TryGetValue(type, out converter)
305   Записывает в converter значение s_typeToObjectConverter.GetOrAdd(type, (IRedisConverter<object>)Activator.CreateInstance(typeof(RedisObjectConverter<>).MakeGenericType(type))!)
307 Возвращает converter
```

<a id="sym-16093"></a>

## Serialize

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 327 · method

```
Serialize(T value)
```

AST · строки 327–330

```
329 Возвращает CachedConverter<T>.Converter.ToRedisValue(value)
```

<a id="sym-16094"></a>

## Serialize

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 338 · method

```
Serialize(T[] inputs)
```

AST · строки 338–348

```
340 Объявляет — RedisValue[] outputs = new RedisValue[inputs.Length];
342 Цикл — for (int idx = 0; idx < inputs.Length; idx++)
344   Записывает в outputs[idx] значение Serialize<T>(inputs[idx])
347 Возвращает outputs
```

<a id="sym-16095"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 356 · method

```
Deserialize(RedisValue value, Type type)
```

AST · строки 356–359

```
358 Возвращает GetObjectConverter(type).FromRedisValue(value)
```

<a id="sym-16096"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 367 · method

```
Deserialize(RedisValue value)
```

AST · строки 367–370

```
369 Возвращает CachedConverter<T>.Converter.FromRedisValue(value)
```

<a id="sym-16097"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 378 · method

```
Deserialize(RedisValue[] inputs)
```

AST · строки 378–388

```
380 Объявляет — T[] outputs = new T[inputs.Length];
382 Цикл — for (int idx = 0; idx < inputs.Length; idx++)
384   Записывает в outputs[idx] значение Deserialize<T>(inputs[idx])
387 Возвращает outputs
```

<a id="sym-16098"></a>

## DeserializeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 402 · method

```
DeserializeAsync(this Task<RedisValue> value)
```

AST · строки 402–413

```
404 Объявляет — RedisValue result = await value;
405 Если result.IsNull
407   Возвращает default!
410 Иначе
411   Возвращает RedisSerializer.Deserialize<T>(await value)
```

<a id="sym-16099"></a>

## DeserializeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSerializer.cs, строка 421 · method

```
DeserializeAsync(this Task<RedisValue[]> values)
```

AST · строки 421–424

```
423 Возвращает RedisSerializer.Deserialize<T>(await values)
```

<a id="sym-16100"></a>

## RedisSet

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 14 · method

```
RedisSet(IDatabaseAsync Database, RedisSetKey<TElement> Key)
```

Комментарий исходника

```
<summary>
Represents a typed Redis set with a given key
</summary>
<typeparam name="TElement"></typeparam>
```

<a id="sym-16101"></a>

## SetContains

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 24 · method

```
SetContains(this RedisSet<TElement> target, TElement value)
```

AST · строки 24–25

```
25 Результат выражения — target.Key.SetContains(value)
```

<a id="sym-16102"></a>

## SetLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 28 · method

```
SetLengthEqual(this RedisSet<TElement> target, long length)
```

AST · строки 28–29

```
29 Результат выражения — target.Key.SetLengthEqual(length)
```

<a id="sym-16103"></a>

## SetLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 32 · method

```
SetLengthGreaterThan(this RedisSet<TElement> target, long length)
```

AST · строки 32–33

```
33 Результат выражения — target.Key.SetLengthGreaterThan(length)
```

<a id="sym-16104"></a>

## SetLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 36 · method

```
SetLengthLessThan(this RedisSet<TElement> target, long length)
```

AST · строки 36–37

```
37 Результат выражения — target.Key.SetLengthLessThan(length)
```

<a id="sym-16105"></a>

## SetNotContains

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 40 · method

```
SetNotContains(this RedisSet<TElement> target, TElement value)
```

AST · строки 40–41

```
41 Результат выражения — target.Key.SetNotContains(value)
```

<a id="sym-16106"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 48 · method

```
AddAsync(this RedisSet<TElement> target, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 48–49

```
49 Результат выражения — target.Database.SetAddAsync(target.Key, item, flags)
```

<a id="sym-16107"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 52 · method

```
AddAsync(this RedisSet<TElement> target, TElement[] values, CommandFlags flags = CommandFlags.None)
```

AST · строки 52–53

```
53 Результат выражения — target.Database.SetAddAsync(target.Key, values, flags)
```

<a id="sym-16108"></a>

## ContainsAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 60 · method

```
ContainsAsync(this RedisSet<TElement> target, TElement value, CommandFlags flags = CommandFlags.None)
```

AST · строки 60–61

```
61 Результат выражения — target.Database.SetContainsAsync(target.Key, value, flags)
```

<a id="sym-16109"></a>

## LengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 68 · method

```
LengthAsync(this RedisSet<TElement> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 68–69

```
69 Результат выражения — target.Database.SetLengthAsync(target.Key, flags)
```

<a id="sym-16110"></a>

## MembersAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 76 · method

```
MembersAsync(this RedisSet<TElement> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 76–77

```
77 Результат выражения — target.Database.SetMembersAsync(target.Key, flags)
```

<a id="sym-16111"></a>

## PopAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 84 · method

```
PopAsync(this RedisSet<TElement> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 84–85

```
85 Результат выражения — target.Database.SetPopAsync(target.Key, flags)
```

<a id="sym-16112"></a>

## PopAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 88 · method

```
PopAsync(this RedisSet<TElement> target, long count, CommandFlags flags = CommandFlags.None)
```

AST · строки 88–89

```
89 Результат выражения — target.Database.SetPopAsync(target.Key, count, flags)
```

<a id="sym-16113"></a>

## RandomMemberAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 96 · method

```
RandomMemberAsync(this RedisSet<TElement> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 96–97

```
97 Результат выражения — target.Database.SetRandomMemberAsync(target.Key, flags)
```

<a id="sym-16114"></a>

## RemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 104 · method

```
RemoveAsync(this RedisSet<TElement> target, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 104–105

```
105 Результат выражения — target.Database.SetRemoveAsync(target.Key, item, flags)
```

<a id="sym-16115"></a>

## RemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 108 · method

```
RemoveAsync(this RedisSet<TElement> target, TElement[] values, CommandFlags flags = CommandFlags.None)
```

AST · строки 108–109

```
109 Результат выражения — target.Database.SetRemoveAsync(target.Key, values, flags)
```

<a id="sym-16116"></a>

## ScanAsync

Source/Programs/Shared/EpicGames.Redis/RedisSet.cs, строка 116 · method

```
ScanAsync(this RedisSet<TElement> target, RedisValue pattern = default, int pageSize = 250, long cursor = 0, int pageOffset = 0, CommandFlags flags = CommandFlags.None)
```

AST · строки 116–117

```
117 Результат выражения — target.Database.SetScanAsync(target.Key, pattern, pageSize, cursor, pageOffset, flags)
```

<a id="sym-16117"></a>

## RedisSetKey

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 14 · method

```
RedisSetKey(RedisKey Inner)
```

Границы Ctags с фрагментами · строки 14–21

```
20 Вложенное определение — public static implicit operator RedisSetKey<TElement>(string key) => new(new RedisKey(key));
```

<a id="sym-16118"></a>

## SetContains

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 31 · method

```
SetContains(this RedisSetKey<TElement> key, TElement value)
```

AST · строки 31–32

```
32 Результат выражения — Condition.SetContains(key.Inner, RedisSerializer.Serialize(value))
```

<a id="sym-16119"></a>

## SetLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 35 · method

```
SetLengthEqual(this RedisSetKey<TElement> key, long length)
```

AST · строки 35–36

```
36 Результат выражения — Condition.SetLengthEqual(key.Inner, length)
```

<a id="sym-16120"></a>

## SetLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 39 · method

```
SetLengthGreaterThan(this RedisSetKey<TElement> key, long length)
```

AST · строки 39–40

```
40 Результат выражения — Condition.SetLengthGreaterThan(key.Inner, length)
```

<a id="sym-16121"></a>

## SetLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 43 · method

```
SetLengthLessThan(this RedisSetKey<TElement> key, long length)
```

AST · строки 43–44

```
44 Результат выражения — Condition.SetLengthLessThan(key.Inner, length)
```

<a id="sym-16122"></a>

## SetNotContains

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 47 · method

```
SetNotContains(this RedisSetKey<TElement> key, TElement value)
```

AST · строки 47–48

```
48 Результат выражения — Condition.SetNotContains(key.Inner, RedisSerializer.Serialize(value))
```

<a id="sym-16123"></a>

## SetAddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 55 · method

```
SetAddAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 55–58

```
57 Возвращает target.SetAddAsync(key.Inner, RedisSerializer.Serialize(item), flags)
```

<a id="sym-16124"></a>

## SetAddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 61 · method

```
SetAddAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, TElement[] values, CommandFlags flags = CommandFlags.None)
```

AST · строки 61–64

```
63 Возвращает target.SetAddAsync(key.Inner, RedisSerializer.Serialize(values), flags)
```

<a id="sym-16125"></a>

## SetContainsAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 71 · method

```
SetContainsAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, TElement value, CommandFlags flags = CommandFlags.None)
```

AST · строки 71–74

```
73 Возвращает target.SetContainsAsync(key.Inner, RedisSerializer.Serialize(value), flags)
```

<a id="sym-16126"></a>

## SetLengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 81 · method

```
SetLengthAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 81–84

```
83 Возвращает target.SetLengthAsync(key.Inner, flags)
```

<a id="sym-16127"></a>

## SetMembersAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 91 · method

```
SetMembersAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 91–94

```
93 Возвращает target.SetMembersAsync(key.Inner, flags).DeserializeAsync<TElement>()
```

<a id="sym-16128"></a>

## SetPopAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 101 · method

```
SetPopAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 101–104

```
103 Возвращает target.SetPopAsync(key.Inner, flags).DeserializeAsync<TElement>()
```

<a id="sym-16129"></a>

## SetPopAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 107 · method

```
SetPopAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, long count, CommandFlags flags = CommandFlags.None)
```

AST · строки 107–110

```
109 Возвращает target.SetPopAsync(key.Inner, count, flags).DeserializeAsync<TElement>()
```

<a id="sym-16130"></a>

## SetRandomMemberAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 117 · method

```
SetRandomMemberAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 117–118

```
118 Результат выражения — target.SetRandomMemberAsync(key.Inner, flags).DeserializeAsync<TElement>()
```

<a id="sym-16131"></a>

## SetRandomMembersAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 125 · method

```
SetRandomMembersAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, long count, CommandFlags flags = CommandFlags.None)
```

AST · строки 125–126

```
126 Результат выражения — target.SetRandomMembersAsync(key.Inner, count, flags).DeserializeAsync<TElement>()
```

<a id="sym-16132"></a>

## SetRemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 133 · method

```
SetRemoveAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, TElement item, CommandFlags flags = CommandFlags.None)
```

AST · строки 133–136

```
135 Возвращает target.SetRemoveAsync(key.Inner, RedisSerializer.Serialize(item), flags)
```

<a id="sym-16133"></a>

## SetRemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 139 · method

```
SetRemoveAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, TElement[] values, CommandFlags flags = CommandFlags.None)
```

AST · строки 139–142

```
141 Возвращает target.SetRemoveAsync(key.Inner, RedisSerializer.Serialize(values), flags)
```

<a id="sym-16134"></a>

## SetScanAsync

Source/Programs/Shared/EpicGames.Redis/RedisSetKey.cs, строка 149 · method

```
SetScanAsync(this IDatabaseAsync target, RedisSetKey<TElement> key, RedisValue pattern = default, int pageSize = 250, long cursor = 0, int pageOffset = 0, CommandFlags flags = CommandFlags.None)
```

AST · строки 149–155

```
151 Перебор — await foreach (RedisValue value in target.SetScanAsync(key.Inner, pattern, pageSize, cursor, pageOffset, flags))
153   Передаёт управление итератору — yield return RedisSerializer.Deserialize<TElement>(value);
```

<a id="sym-16135"></a>

## RedisSortedSet

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 13 · method

```
RedisSortedSet(IDatabaseAsync Database, RedisSortedSetKey<TElement> Key)
```

Комментарий исходника

```
<summary>
Represents a typed Redis sorted set with a given key
</summary>
```

<a id="sym-16136"></a>

## SortedSetContains

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 23 · method

```
SortedSetContains(this RedisSortedSet<TElement> target, TElement value)
```

AST · строки 23–24

```
24 Результат выражения — target.Key.SortedSetContains(value)
```

<a id="sym-16137"></a>

## SortedSetEqual

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 27 · method

```
SortedSetEqual(this RedisSortedSet<TElement> target, TElement value, RedisValue score)
```

AST · строки 27–28

```
28 Результат выражения — target.Key.SortedSetEqual(value, score)
```

<a id="sym-16138"></a>

## SortedSetLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 31 · method

```
SortedSetLengthEqual(this RedisSortedSet<TElement> target, long length)
```

AST · строки 31–32

```
32 Результат выражения — target.Key.SortedSetLengthLessThan(length)
```

<a id="sym-16139"></a>

## SortedSetLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 35 · method

```
SortedSetLengthGreaterThan(this RedisSortedSet<TElement> target, long length)
```

AST · строки 35–36

```
36 Результат выражения — target.Key.SortedSetLengthGreaterThan(length)
```

<a id="sym-16140"></a>

## SortedSetLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 39 · method

```
SortedSetLengthLessThan(this RedisSortedSet<TElement> target, long length)
```

AST · строки 39–40

```
40 Результат выражения — target.Key.SortedSetLengthLessThan(length)
```

<a id="sym-16141"></a>

## SortedSetNotContains

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 43 · method

```
SortedSetNotContains(this RedisSortedSet<TElement> target, TElement value)
```

AST · строки 43–44

```
44 Результат выражения — target.Key.SortedSetNotContains(value)
```

<a id="sym-16142"></a>

## SortedSetNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 47 · method

```
SortedSetNotEqual(this RedisSortedSet<TElement> target, TElement value, RedisValue score)
```

AST · строки 47–48

```
48 Результат выражения — target.Key.SortedSetNotEqual(value, score)
```

<a id="sym-16143"></a>

## SortedSetScoreExists

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 51 · method

```
SortedSetScoreExists(this RedisSortedSet<TElement> target, RedisValue score)
```

AST · строки 51–52

```
52 Результат выражения — target.Key.SortedSetScoreExists(score)
```

<a id="sym-16144"></a>

## SortedSetScoreExists

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 55 · method

```
SortedSetScoreExists(this RedisSortedSet<TElement> target, RedisValue score, RedisValue count)
```

AST · строки 55–56

```
56 Результат выражения — target.Key.SortedSetScoreExists(score, count)
```

<a id="sym-16145"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 63 · method

```
AddAsync(this RedisSortedSet<TElement> target, TElement value, double score, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 63–64

```
64 Результат выражения — target.Database.SortedSetAddAsync(target.Key, value, score, when, flags)
```

<a id="sym-16146"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 67 · method

```
AddAsync(this RedisSortedSet<TElement> target, SortedSetEntry<TElement>[] values, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 67–68

```
68 Результат выражения — target.Database.SortedSetAddAsync(target.Key, values, when, flags)
```

<a id="sym-16147"></a>

## LengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 75 · method

```
LengthAsync(this RedisSortedSet<TElement> target, double min = Double.NegativeInfinity, double max = Double.PositiveInfinity, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 75–76

```
76 Результат выражения — target.Database.SortedSetLengthAsync(target.Key, min, max, exclude, flags)
```

<a id="sym-16148"></a>

## LengthByValueAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 83 · method

```
LengthByValueAsync(this RedisSortedSet<TElement> target, TElement min, TElement max, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 83–84

```
84 Результат выражения — target.Database.SortedSetLengthByValueAsync(target.Key, min, max, exclude, flags)
```

<a id="sym-16149"></a>

## RangeByRankAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 91 · method

```
RangeByRankAsync(this RedisSortedSet<TElement> target, long start = 0, long stop = -1, Order order = Order.Ascending, CommandFlags flags = CommandFlags.None)
```

AST · строки 91–92

```
92 Результат выражения — target.Database.SortedSetRangeByRankAsync(target.Key, start, stop, order, flags)
```

<a id="sym-16150"></a>

## RangeByRankWithScoresAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 99 · method

```
RangeByRankWithScoresAsync(this RedisSortedSet<TElement> target, long start, long stop = -1, Order order = Order.Ascending, CommandFlags flags = CommandFlags.None)
```

AST · строки 99–100

```
100 Результат выражения — target.Database.SortedSetRangeByRankWithScoresAsync(target.Key, start, stop, order, flags)
```

<a id="sym-16151"></a>

## RangeByScoreAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 107 · method

```
RangeByScoreAsync(this RedisSortedSet<TElement> target, double start = Double.NegativeInfinity, double stop = Double.PositiveInfinity, Exclude exclude = Exclude.None, Order order = Order.Ascending, long skip = 0L, long take = -1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 107–108

```
108 Результат выражения — target.Database.SortedSetRangeByScoreAsync(target.Key, start, stop, exclude, order, skip, take, flags)
```

<a id="sym-16152"></a>

## SortedSetRangeByScoreWithScoresAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 115 · method

```
SortedSetRangeByScoreWithScoresAsync(this RedisSortedSet<TElement> target, double start = Double.NegativeInfinity, double stop = Double.PositiveInfinity, Exclude exclude = Exclude.None, Order order = Order.Ascending, long skip = 0L, long take = -1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 115–116

```
116 Результат выражения — target.Database.SortedSetRangeByScoreWithScoresAsync(target.Key, start, stop, exclude, order, skip, take, flags)
```

<a id="sym-16153"></a>

## RangeByValueAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 123 · method

```
RangeByValueAsync(this RedisSortedSet<TElement> target, TElement min, TElement max, Exclude exclude = Exclude.None, Order order = Order.Ascending, long skip = 0L, long take = -1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 123–124

```
124 Результат выражения — target.Database.SortedSetRangeByValueAsync(target.Key, min, max, exclude, order, skip, take, flags)
```

<a id="sym-16154"></a>

## RankAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 131 · method

```
RankAsync(this RedisSortedSet<TElement> target, TElement item, Order order = Order.Ascending, CommandFlags flags = CommandFlags.None)
```

AST · строки 131–132

```
132 Результат выражения — target.Database.SortedSetRankAsync(target.Key, item, order, flags)
```

<a id="sym-16155"></a>

## RemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 139 · method

```
RemoveAsync(this RedisSortedSet<TElement> target, TElement value, CommandFlags flags = CommandFlags.None)
```

AST · строки 139–140

```
140 Результат выражения — target.Database.SortedSetRemoveAsync(target.Key, value, flags)
```

<a id="sym-16156"></a>

## RemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 143 · method

```
RemoveAsync(this RedisSortedSet<TElement> target, TElement[] values, CommandFlags flags = CommandFlags.None)
```

AST · строки 143–144

```
144 Результат выражения — target.Database.SortedSetRemoveAsync(target.Key, values, flags)
```

<a id="sym-16157"></a>

## RemoveRangeByRankAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 151 · method

```
RemoveRangeByRankAsync(this RedisSortedSet<TElement> target, long start, long stop, CommandFlags flags = CommandFlags.None)
```

AST · строки 151–152

```
152 Результат выражения — target.Database.SortedSetRemoveRangeByRankAsync(target.Key, start, stop, flags)
```

<a id="sym-16158"></a>

## RemoveRangeByScoreAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 159 · method

```
RemoveRangeByScoreAsync(this RedisSortedSet<TElement> target, double start, double stop, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 159–160

```
160 Результат выражения — target.Database.SortedSetRemoveRangeByScoreAsync(target.Key, start, stop, exclude, flags)
```

<a id="sym-16159"></a>

## RemoveRangeByValueAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 167 · method

```
RemoveRangeByValueAsync(this RedisSortedSet<TElement> target, TElement min, TElement max, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 167–168

```
168 Результат выражения — target.Database.SortedSetRemoveRangeByValueAsync(target.Key, min, max, exclude, flags)
```

<a id="sym-16160"></a>

## ScanAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 175 · method

```
ScanAsync(this RedisSortedSet<TElement> target, RedisValue pattern = default, int pageSize = 250, long cursor = 0, int pageOffset = 0, CommandFlags flags = CommandFlags.None)
```

AST · строки 175–176

```
176 Результат выражения — target.Database.SortedSetScanAsync(target.Key, pattern, pageSize, cursor, pageOffset, flags)
```

<a id="sym-16161"></a>

## ScoreAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 183 · method

```
ScoreAsync(this RedisSortedSet<TElement> target, TElement member, CommandFlags flags = CommandFlags.None)
```

AST · строки 183–184

```
184 Результат выражения — target.Database.SortedSetScoreAsync(target.Key, member, flags)
```

<a id="sym-16162"></a>

## UpdateAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 191 · method

```
UpdateAsync(this RedisSortedSet<TElement> target, TElement member, double score, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 191–192

```
192 Результат выражения — target.Database.SortedSetUpdateAsync(target.Key, member, score, when, flags)
```

<a id="sym-16163"></a>

## UpdateAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSet.cs, строка 195 · method

```
UpdateAsync(this RedisSortedSet<TElement> target, SortedSetEntry<TElement>[] values, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 195–196

```
196 Результат выражения — target.Database.SortedSetUpdateAsync(target.Key, values, when, flags)
```

<a id="sym-16164"></a>

## RedisSortedSetKey

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 15 · method

```
RedisSortedSetKey(RedisKey Inner)
```

Границы Ctags с фрагментами · строки 15–22

```
21 Вложенное определение — public static implicit operator RedisSortedSetKey<TElement>(string key) => new(new RedisKey(key));
```

<a id="sym-16165"></a>

## SortedSetEntry

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 49 · method

```
SortedSetEntry(SortedSetEntry entry)
```

Границы Ctags · строки 49–54

```
51 Записывает в Element значение RedisSerializer.Deserialize<T>(entry.Element)!
52 Записывает в ElementValue значение entry.Element
53 Записывает в Score значение entry.Score
```

<a id="sym-16166"></a>

## SortedSetEntry

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 61 · method

```
SortedSetEntry(T element, double score)
```

Границы Ctags · строки 61–66

```
63 Записывает в Element значение element
64 Записывает в ElementValue значение RedisSerializer.Serialize<T>(element)
65 Записывает в Score значение score
```

<a id="sym-16167"></a>

## Deconstruct

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 73 · method

```
Deconstruct(out T outElement, out double outScore)
```

AST · строки 73–77

```
75 Записывает в outElement значение Element
76 Записывает в outScore значение Score
```

<a id="sym-16168"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 84 · method

```
GetHashCode()
```

AST · строки 84–85

```
85 Результат выражения — HashCode.Combine(Score, Element)
```

<a id="sym-16169"></a>

## operator ==

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 100 · method

```
operator ==(SortedSetEntry<T> a, SortedSetEntry<T> b)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16170"></a>

## operator !=

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 104 · method

```
operator !=(SortedSetEntry<T> a, SortedSetEntry<T> b)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16171"></a>

## operator <=

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 108 · method

```
operator <=(SortedSetEntry<T> a, SortedSetEntry<T> b)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16172"></a>

## operator <

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 112 · method

```
operator <(SortedSetEntry<T> a, SortedSetEntry<T> b)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16173"></a>

## operator >

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 120 · method

```
operator >(SortedSetEntry<T> a, SortedSetEntry<T> b)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16174"></a>

## SortedSetContains

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 132 · method

```
SortedSetContains(this RedisSortedSetKey<TElement> key, TElement value)
```

AST · строки 132–133

```
133 Результат выражения — Condition.SortedSetContains(key.Inner, RedisSerializer.Serialize(value))
```

<a id="sym-16175"></a>

## SortedSetEqual

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 136 · method

```
SortedSetEqual(this RedisSortedSetKey<TElement> key, TElement value, RedisValue score)
```

AST · строки 136–137

```
137 Результат выражения — Condition.SortedSetEqual(key.Inner, RedisSerializer.Serialize(value), score)
```

<a id="sym-16176"></a>

## SortedSetLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 140 · method

```
SortedSetLengthEqual(this RedisSortedSetKey<TElement> key, long length)
```

AST · строки 140–141

```
141 Результат выражения — Condition.SortedSetLengthEqual(key.Inner, length)
```

<a id="sym-16177"></a>

## SortedSetLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 144 · method

```
SortedSetLengthGreaterThan(this RedisSortedSetKey<TElement> key, long length)
```

AST · строки 144–145

```
145 Результат выражения — Condition.SortedSetLengthGreaterThan(key.Inner, length)
```

<a id="sym-16178"></a>

## SortedSetLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 148 · method

```
SortedSetLengthLessThan(this RedisSortedSetKey<TElement> key, long length)
```

AST · строки 148–149

```
149 Результат выражения — Condition.SortedSetLengthLessThan(key.Inner, length)
```

<a id="sym-16179"></a>

## SortedSetNotContains

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 152 · method

```
SortedSetNotContains(this RedisSortedSetKey<TElement> key, TElement value)
```

AST · строки 152–153

```
153 Результат выражения — Condition.SortedSetNotContains(key.Inner, RedisSerializer.Serialize(value))
```

<a id="sym-16180"></a>

## SortedSetNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 156 · method

```
SortedSetNotEqual(this RedisSortedSetKey<TElement> key, TElement value, RedisValue score)
```

AST · строки 156–157

```
157 Результат выражения — Condition.SortedSetNotEqual(key.Inner, RedisSerializer.Serialize(value), score)
```

<a id="sym-16181"></a>

## SortedSetScoreExists

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 160 · method

```
SortedSetScoreExists(this RedisSortedSetKey<TElement> key, RedisValue score)
```

AST · строки 160–161

```
161 Результат выражения — Condition.SortedSetScoreExists(key.Inner, score)
```

<a id="sym-16182"></a>

## SortedSetScoreExists

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 164 · method

```
SortedSetScoreExists(this RedisSortedSetKey<TElement> key, RedisValue score, RedisValue count)
```

AST · строки 164–165

```
165 Результат выражения — Condition.SortedSetScoreExists(key.Inner, score, count)
```

<a id="sym-16183"></a>

## SortedSetAddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 172 · method

```
SortedSetAddAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement value, double score, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 172–175

```
174 Возвращает target.SortedSetAddAsync(key.Inner, RedisSerializer.Serialize(value), score, when, flags)
```

<a id="sym-16184"></a>

## SortedSetAddAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 178 · method

```
SortedSetAddAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, SortedSetEntry<TElement>[] values, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 178–181

```
180 Возвращает target.SortedSetAddAsync(key.Inner, values.ConvertAll(x => new SortedSetEntry(x.ElementValue, x.Score)), when, flags)
```

<a id="sym-16185"></a>

## SortedSetLengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 188 · method

```
SortedSetLengthAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, double min = Double.NegativeInfinity, double max = Double.PositiveInfinity, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 188–191

```
190 Возвращает target.SortedSetLengthAsync(key.Inner, min, max, exclude, flags)
```

<a id="sym-16186"></a>

## SortedSetLengthByValueAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 198 · method

```
SortedSetLengthByValueAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement min, TElement max, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 198–201

```
200 Возвращает target.SortedSetLengthByValueAsync(key.Inner, RedisSerializer.Serialize(min), RedisSerializer.Serialize(max), exclude, flags)
```

<a id="sym-16187"></a>

## SortedSetRandomMemberAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 208 · method

```
SortedSetRandomMemberAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 208–211

```
210 Возвращает target.SortedSetRandomMemberAsync(key.Inner, flags).DeserializeAsync<TElement>()
```

<a id="sym-16188"></a>

## SortedSetRandomMembersAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 218 · method

```
SortedSetRandomMembersAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, long count, CommandFlags flags = CommandFlags.None)
```

AST · строки 218–221

```
220 Возвращает target.SortedSetRandomMembersAsync(key.Inner, count, flags).DeserializeAsync<TElement>()
```

<a id="sym-16189"></a>

## SortedSetRangeByRankAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 228 · method

```
SortedSetRangeByRankAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, long start = 0, long stop = -1, Order order = Order.Ascending, CommandFlags flags = CommandFlags.None)
```

AST · строки 228–231

```
230 Возвращает target.SortedSetRangeByRankAsync(key.Inner, start, stop, order, flags).DeserializeAsync<TElement>()
```

<a id="sym-16190"></a>

## SortedSetRangeByRankWithScoresAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 238 · method

```
SortedSetRangeByRankWithScoresAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, long start = 0, long stop = -1, Order order = Order.Ascending, CommandFlags flags = CommandFlags.None)
```

AST · строки 238–242

```
240 Объявляет — SortedSetEntry[] values = await target.SortedSetRangeByRankWithScoresAsync(key.Inner, start, stop, order, flags);
241 Возвращает Array.ConvertAll(values, x => new SortedSetEntry<TElement>(x))
```

<a id="sym-16191"></a>

## SortedSetRangeByScoreAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 249 · method

```
SortedSetRangeByScoreAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, double start = Double.NegativeInfinity, double stop = Double.PositiveInfinity, Exclude exclude = Exclude.None, Order order = Order.Ascending, long skip = 0L, long take = -1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 249–252

```
251 Возвращает target.SortedSetRangeByScoreAsync(key.Inner, start, stop, exclude, order, skip, take, flags).DeserializeAsync<TElement>()
```

<a id="sym-16192"></a>

## SortedSetRangeByScoreWithScoresAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 259 · method

```
SortedSetRangeByScoreWithScoresAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, double start = Double.NegativeInfinity, double stop = Double.PositiveInfinity, Exclude exclude = Exclude.None, Order order = Order.Ascending, long skip = 0L, long take = -1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 259–263

```
261 Объявляет — SortedSetEntry[] values = await target.SortedSetRangeByScoreWithScoresAsync(key.Inner, start, stop, exclude, order, skip, take, flags);
262 Возвращает Array.ConvertAll(values, x => new SortedSetEntry<TElement>(x))
```

<a id="sym-16193"></a>

## SortedSetRangeByValueAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 270 · method

```
SortedSetRangeByValueAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement min, TElement max, Exclude exclude = Exclude.None, Order order = Order.Ascending, long skip = 0L, long take = -1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 270–273

```
272 Возвращает target.SortedSetRangeByValueAsync(key.Inner, RedisSerializer.Serialize(min), RedisSerializer.Serialize(max), exclude, order, skip, take, flags).DeserializeAsync<TElement>()
```

<a id="sym-16194"></a>

## SortedSetRankAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 280 · method

```
SortedSetRankAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement item, Order order = Order.Ascending, CommandFlags flags = CommandFlags.None)
```

AST · строки 280–283

```
282 Возвращает target.SortedSetRankAsync(key.Inner, RedisSerializer.Serialize(item), order, flags)
```

<a id="sym-16195"></a>

## SortedSetRemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 290 · method

```
SortedSetRemoveAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement value, CommandFlags flags = CommandFlags.None)
```

AST · строки 290–293

```
292 Возвращает target.SortedSetRemoveAsync(key.Inner, RedisSerializer.Serialize(value), flags)
```

<a id="sym-16196"></a>

## SortedSetRemoveAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 296 · method

```
SortedSetRemoveAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement[] values, CommandFlags flags = CommandFlags.None)
```

AST · строки 296–299

```
298 Возвращает target.SortedSetRemoveAsync(key.Inner, RedisSerializer.Serialize(values), flags)
```

<a id="sym-16197"></a>

## SortedSetRemoveRangeByRankAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 306 · method

```
SortedSetRemoveRangeByRankAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, long start, long stop, CommandFlags flags = CommandFlags.None)
```

AST · строки 306–309

```
308 Возвращает target.SortedSetRemoveRangeByRankAsync(key.Inner, start, stop, flags)
```

<a id="sym-16198"></a>

## SortedSetRemoveRangeByScoreAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 316 · method

```
SortedSetRemoveRangeByScoreAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, double start, double stop, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 316–319

```
318 Возвращает target.SortedSetRemoveRangeByScoreAsync(key.Inner, start, stop, exclude, flags)
```

<a id="sym-16199"></a>

## SortedSetRemoveRangeByValueAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 326 · method

```
SortedSetRemoveRangeByValueAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement min, TElement max, Exclude exclude = Exclude.None, CommandFlags flags = CommandFlags.None)
```

AST · строки 326–329

```
328 Возвращает target.SortedSetRemoveRangeByValueAsync(key.Inner, RedisSerializer.Serialize(min), RedisSerializer.Serialize(max), exclude, flags)
```

<a id="sym-16200"></a>

## SortedSetScanAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 336 · method

```
SortedSetScanAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, RedisValue pattern = default, int pageSize = 250, long cursor = 0, int pageOffset = 0, CommandFlags flags = CommandFlags.None)
```

AST · строки 336–342

```
338 Перебор — await foreach (SortedSetEntry entry in target.SortedSetScanAsync(key.Inner, pattern, pageSize, cursor, pageOffset, flags))
340   Передаёт управление итератору — yield return new SortedSetEntry<TElement>(entry);
```

<a id="sym-16201"></a>

## SortedSetScoreAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 349 · method

```
SortedSetScoreAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement member, CommandFlags flags = CommandFlags.None)
```

AST · строки 349–352

```
351 Возвращает target.SortedSetScoreAsync(key.Inner, RedisSerializer.Serialize(member), flags)
```

<a id="sym-16202"></a>

## SortedSetUpdateAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 359 · method

```
SortedSetUpdateAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, TElement member, double score, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 359–362

```
361 Возвращает target.SortedSetUpdateAsync(key.Inner, RedisSerializer.Serialize(member), score, when, flags)
```

<a id="sym-16203"></a>

## SortedSetUpdateAsync

Source/Programs/Shared/EpicGames.Redis/RedisSortedSetKey.cs, строка 365 · method

```
SortedSetUpdateAsync(this IDatabaseAsync target, RedisSortedSetKey<TElement> key, SortedSetEntry<TElement>[] values, SortedSetWhen when = SortedSetWhen.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 365–368

```
367 Возвращает target.SortedSetUpdateAsync(key.Inner, values.ConvertAll(x => new SortedSetEntry(RedisSerializer.Serialize(x.Element), x.Score)), when, flags)
```

<a id="sym-16204"></a>

## RedisString

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 15 · method

```
RedisString(IDatabaseAsync Database, RedisStringKey<TValue> Key)
```

Комментарий исходника

```
<summary>
Accessor for a typed Redis string
</summary>
<param name="Database">Database to operate on</param>
<param name="Key">Key for the string</param>
<typeparam name="TValue">Type of element stored in the string</typeparam>
```

<a id="sym-16205"></a>

## StringEqual

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 25 · method

```
StringEqual(this RedisString<TElement> target, TElement value)
```

AST · строки 25–26

```
26 Результат выражения — target.Key.StringEqual(value)
```

<a id="sym-16206"></a>

## StringLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 29 · method

```
StringLengthEqual(this RedisString<TElement> target, long length)
```

AST · строки 29–30

```
30 Результат выражения — target.Key.StringLengthEqual(length)
```

<a id="sym-16207"></a>

## StringLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 33 · method

```
StringLengthGreaterThan(this RedisString<TElement> target, long length)
```

AST · строки 33–34

```
34 Результат выражения — target.Key.StringLengthGreaterThan(length)
```

<a id="sym-16208"></a>

## StringLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 37 · method

```
StringLengthLessThan(this RedisString<TElement> target, long length)
```

AST · строки 37–38

```
38 Результат выражения — target.Key.StringLengthLessThan(length)
```

<a id="sym-16209"></a>

## StringNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 41 · method

```
StringNotEqual(this RedisString<TElement> target, TElement value)
```

AST · строки 41–42

```
42 Результат выражения — target.Key.StringNotEqual(value)
```

<a id="sym-16210"></a>

## StringDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 49 · method

```
StringDecrementAsync(this RedisString<long> target, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 49–50

```
50 Результат выражения — target.Database.StringDecrementAsync(target.Key, value, flags)
```

<a id="sym-16211"></a>

## StringDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 53 · method

```
StringDecrementAsync(this RedisString<double> target, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 53–54

```
54 Результат выражения — target.Database.StringDecrementAsync(target.Key, value, flags)
```

<a id="sym-16212"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 61 · method

```
GetAsync(this RedisString<TValue> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 61–62

```
62 Результат выражения — target.Database.StringGetAsync(target.Key, flags)
```

<a id="sym-16213"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 65 · method

```
GetAsync(this RedisString<TValue> target, TValue defaultValue, CommandFlags flags = CommandFlags.None)
```

AST · строки 65–66

```
66 Результат выражения — target.Database.StringGetAsync(target.Key, defaultValue, flags)
```

<a id="sym-16214"></a>

## IncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 73 · method

```
IncrementAsync(this RedisString<long> target, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 73–74

```
74 Результат выражения — target.Database.StringIncrementAsync(target.Key, value, flags)
```

<a id="sym-16215"></a>

## LengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 81 · method

```
LengthAsync(this RedisString<TValue> target, CommandFlags flags = CommandFlags.None)
```

AST · строки 81–82

```
82 Результат выражения — target.Database.StringLengthAsync(target.Key, flags)
```

<a id="sym-16216"></a>

## SetAsync

Source/Programs/Shared/EpicGames.Redis/RedisString.cs, строка 89 · method

```
SetAsync(this RedisString<TValue> target, TValue value, TimeSpan? expiry = null, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 89–90

```
90 Результат выражения — target.Database.StringSetAsync<TValue>(target.Key, value, expiry, when, flags)
```

<a id="sym-16217"></a>

## RedisStringKey

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 15 · method

```
RedisStringKey(RedisKey Inner)
```

Границы Ctags с фрагментами · строки 15–22

```
21 Вложенное определение — public static implicit operator RedisStringKey<TValue>(string key) => new(new RedisKey(key));
```

<a id="sym-16218"></a>

## StringEqual

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 32 · method

```
StringEqual(this RedisStringKey<TElement> key, TElement value)
```

AST · строки 32–33

```
33 Результат выражения — Condition.StringEqual(key.Inner, RedisSerializer.Serialize(value))
```

<a id="sym-16219"></a>

## StringLengthEqual

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 36 · method

```
StringLengthEqual(this RedisStringKey<TElement> key, long length)
```

AST · строки 36–37

```
37 Результат выражения — Condition.StringLengthEqual(key.Inner, length)
```

<a id="sym-16220"></a>

## StringLengthGreaterThan

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 40 · method

```
StringLengthGreaterThan(this RedisStringKey<TElement> key, long length)
```

AST · строки 40–41

```
41 Результат выражения — Condition.StringLengthGreaterThan(key.Inner, length)
```

<a id="sym-16221"></a>

## StringLengthLessThan

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 44 · method

```
StringLengthLessThan(this RedisStringKey<TElement> key, long length)
```

AST · строки 44–45

```
45 Результат выражения — Condition.StringLengthLessThan(key.Inner, length)
```

<a id="sym-16222"></a>

## StringNotEqual

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 48 · method

```
StringNotEqual(this RedisStringKey<TElement> key, TElement value)
```

AST · строки 48–49

```
49 Результат выражения — Condition.StringNotEqual(key.Inner, RedisSerializer.Serialize(value))
```

<a id="sym-16223"></a>

## StringDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 56 · method

```
StringDecrementAsync(this IDatabaseAsync target, RedisKey key, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 56–59

```
58 Возвращает target.StringDecrementAsync(key, value, flags)
```

<a id="sym-16224"></a>

## StringDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 62 · method

```
StringDecrementAsync(this IDatabaseAsync target, RedisStringKey<long> key, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 62–65

```
64 Возвращает target.StringDecrementAsync(key.Inner, value, flags)
```

<a id="sym-16225"></a>

## StringDecrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 68 · method

```
StringDecrementAsync(this IDatabaseAsync target, RedisStringKey<double> key, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 68–71

```
70 Возвращает target.StringDecrementAsync(key.Inner, value, flags)
```

<a id="sym-16226"></a>

## StringGetAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 78 · method

```
StringGetAsync(this IDatabaseAsync target, RedisStringKey<TValue> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 78–86

```
80 Объявляет — RedisValue value = await target.StringGetAsync(key.Inner, flags);
81 Если value.IsNull
83   Возвращает default
85 Возвращает RedisSerializer.Deserialize<TValue>(value)!
```

<a id="sym-16227"></a>

## StringGetAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 89 · method

```
StringGetAsync(this IDatabaseAsync target, RedisStringKey<TValue> key, TValue defaultValue, CommandFlags flags = CommandFlags.None)
```

AST · строки 89–97

```
91 Объявляет — RedisValue value = await target.StringGetAsync(key.Inner, flags);
92 Если value.IsNull
94   Возвращает defaultValue
96 Возвращает RedisSerializer.Deserialize<TValue>(value)!
```

<a id="sym-16228"></a>

## StringIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 104 · method

```
StringIncrementAsync(this IDatabaseAsync target, RedisKey key, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 104–107

```
106 Возвращает target.StringIncrementAsync(key, value, flags)
```

<a id="sym-16229"></a>

## StringIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 110 · method

```
StringIncrementAsync(this IDatabaseAsync target, RedisStringKey<long> key, long value = 1L, CommandFlags flags = CommandFlags.None)
```

AST · строки 110–113

```
112 Возвращает target.StringIncrementAsync(key.Inner, value, flags)
```

<a id="sym-16230"></a>

## StringIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 116 · method

```
StringIncrementAsync(this IDatabaseAsync target, RedisKey key, double value, CommandFlags flags = CommandFlags.None)
```

AST · строки 116–119

```
118 Возвращает target.StringIncrementAsync(key, value, flags)
```

<a id="sym-16231"></a>

## StringIncrementAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 122 · method

```
StringIncrementAsync(this IDatabaseAsync target, RedisStringKey<double> key, double value = 1.0, CommandFlags flags = CommandFlags.None)
```

AST · строки 122–125

```
124 Возвращает target.StringIncrementAsync(key.Inner, value, flags)
```

<a id="sym-16232"></a>

## StringLengthAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 132 · method

```
StringLengthAsync(this IDatabaseAsync target, RedisStringKey<TValue> key, CommandFlags flags = CommandFlags.None)
```

AST · строки 132–135

```
134 Возвращает target.StringLengthAsync(key.Inner, flags)
```

<a id="sym-16233"></a>

## StringSetAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 142 · method

```
StringSetAsync(this IDatabaseAsync target, RedisStringKey<TValue> key, TValue value, TimeSpan? expiry = null, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 142–145

```
144 Возвращает target.StringSetAsync(key.Inner, RedisSerializer.Serialize(value), expiry, when, flags)
```

<a id="sym-16234"></a>

## StringSetAsync

Source/Programs/Shared/EpicGames.Redis/RedisStringKey.cs, строка 148 · method

```
StringSetAsync(this IDatabaseAsync target, KeyValuePair<RedisStringKey<TValue>, TValue>[] pairs, When when = When.Always, CommandFlags flags = CommandFlags.None)
```

AST · строки 148–151

```
150 Возвращает target.StringSetAsync(pairs.ConvertAll(x => new KeyValuePair<RedisKey, RedisValue>(x.Key.Inner, RedisSerializer.Serialize(x.Value))), when, flags)
```

<a id="sym-16235"></a>

## RedisSubscription

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 28 · method

```
RedisSubscription(RedisChannel channel, Action<RedisChannel, RedisValue> handler)
```

Границы Ctags · строки 28–32

```
30 Записывает в _channel значение channel
31 Записывает в _handler значение handler
```

<a id="sym-16236"></a>

## Dispose

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 35 · method

```
Dispose()
```

AST · строки 35–38

```
37 Записывает в _ значение UnsubscribeAsync(CommandFlags.FireAndForget)
```

<a id="sym-16237"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 41 · method

```
DisposeAsync()
```

AST · строки 41–44

```
43 Операция — await UnsubscribeAsync()
```

<a id="sym-16238"></a>

## SubscribeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 51 · method

```
SubscribeAsync(ISubscriber subscriber, CommandFlags flags = CommandFlags.None)
```

AST · строки 51–60

```
53 Если _subscriber != null
55   Выбрасывает исключение — throw new InvalidOperationException("Cannot subscribe to a connection while a subscription is already active");
58 Записывает в _subscriber значение subscriber
59 Операция — await subscriber.SubscribeAsync(_channel, _handler, flags)
```

<a id="sym-16239"></a>

## UnsubscribeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 66 · method

```
UnsubscribeAsync(CommandFlags flags = CommandFlags.None)
```

AST · строки 66–73

```
68 Если _subscriber != null
70   Операция — await _subscriber.UnsubscribeAsync(_channel, _handler, flags)
71   Записывает в _subscriber значение null
```

<a id="sym-16240"></a>

## SubscribeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 84 · method

```
SubscribeAsync(this IConnectionMultiplexer connection, RedisChannel channel, Action<RedisValue> handler, CommandFlags flags = CommandFlags.None)
```

AST · строки 84–87

```
86 Возвращает SubscribeAsync(connection, channel, (_, v) => handler(v), flags)
```

<a id="sym-16241"></a>

## SubscribeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 90 · method

```
SubscribeAsync(this IConnectionMultiplexer connection, RedisChannel channel, Action<RedisChannel, RedisValue> handler, CommandFlags flags = CommandFlags.None)
```

AST · строки 90–95

```
92 Объявляет — RedisSubscription subscription = new(channel, handler);
93 Операция — await subscription.SubscribeAsync(connection.GetSubscriber(), flags)
94 Возвращает subscription
```

<a id="sym-16242"></a>

## SubscribeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 98 · method

```
SubscribeAsync(this IConnectionMultiplexer connection, RedisChannel<T> channel, Action<T> handler, CommandFlags flags = CommandFlags.None)
```

AST · строки 98–102

```
100 Вложенное определение — void Action(RedisChannel _, RedisValue v) => handler(RedisSerializer.Deserialize<T>(v));
101 Возвращает SubscribeAsync(connection, channel.Channel, Action, flags)
```

<a id="sym-16243"></a>

## SubscribeAsync

Source/Programs/Shared/EpicGames.Redis/RedisSubscription.cs, строка 105 · method

```
SubscribeAsync(this IConnectionMultiplexer connection, RedisChannel<T> channel, Action<RedisChannel<T>, T> handler, CommandFlags flags = CommandFlags.None)
```

AST · строки 105–109

```
107 Вложенное определение — void Action(RedisChannel _, RedisValue v) => handler(channel, RedisSerializer.Deserialize<T>(v));
108 Возвращает SubscribeAsync(connection, channel.Channel, Action, flags)
```

<a id="sym-16244"></a>

## RedisEvent

Source/Programs/Shared/EpicGames.Redis/Utility/RedisEvent.cs, строка 26 · method

```
RedisEvent(IConnectionMultiplexer multiplexer, RedisChannel channel, AsyncEvent asyncEvent, RedisSubscription subscription)
```

Границы Ctags · строки 26–32

```
28 Записывает в _multiplexer значение multiplexer
29 Записывает в _channel значение channel
30 Записывает в _asyncEvent значение asyncEvent
31 Записывает в _subscription значение subscription
```

<a id="sym-16245"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisEvent.cs, строка 35 · method

```
DisposeAsync()
```

AST · строки 35–36

```
36 Результат выражения — _subscription.DisposeAsync()
```

<a id="sym-16246"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisEvent.cs, строка 45 · method

```
CreateAsync(IConnectionMultiplexer multiplexer, RedisChannel channel, CancellationToken cancellationToken = default)
```

AST · строки 45–57

```
47 Объявляет — AsyncEvent asyncEvent = new();
49 Объявляет — RedisSubscription subscription = await multiplexer.SubscribeAsync(channel, x => asyncEvent.Pulse());
50 Если cancellationToken.IsCancellationRequested
52   Операция — await subscription.DisposeAsync()
53   Вызывает cancellationToken.ThrowIfCancellationRequested()
56 Возвращает new RedisEvent(multiplexer, channel, asyncEvent, subscription)
```

<a id="sym-16247"></a>

## Pulse

Source/Programs/Shared/EpicGames.Redis/Utility/RedisEvent.cs, строка 62 · method

```
Pulse()
```

AST · строки 62–65

```
64 Записывает в _ значение _multiplexer.GetDatabase().PublishAsync(_channel, RedisValue.EmptyString, CommandFlags.FireAndForget)
```

<a id="sym-16248"></a>

## RedisLock

Source/Programs/Shared/EpicGames.Redis/Utility/RedisLock.cs, строка 26 · method

```
RedisLock(IDatabase database, RedisKey key)
```

Границы Ctags · строки 26–30

```
28 Записывает в _database значение database
29 Записывает в _key значение key
```

<a id="sym-16249"></a>

## Dispose

Source/Programs/Shared/EpicGames.Redis/Utility/RedisLock.cs, строка 33 · method

```
Dispose()
```

AST · строки 33–37

```
35 Вызывает Dispose(true)
36 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-16250"></a>

## Dispose

Source/Programs/Shared/EpicGames.Redis/Utility/RedisLock.cs, строка 43 · method

```
Dispose(bool disposing)
```

AST · строки 43–49

```
45 Если disposing
47   Вызывает DisposeAsync().AsTask().Wait()
```

<a id="sym-16251"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisLock.cs, строка 52 · method

```
DisposeAsync()
```

AST · строки 52–67

```
54 Если _cancellationSource != null
56   Операция — await _cancellationSource.CancelAsync()
58 Если _backgroundTask != null
60   Операция — await _backgroundTask
62 Вызывает _backgroundTask?.Dispose()
63 Вызывает _cancellationSource?.Dispose()
64 Записывает в _backgroundTask значение null
65 Записывает в _cancellationSource значение null
66 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-16252"></a>

## AcquireAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisLock.cs, строка 75 · method

```
AcquireAsync(TimeSpan duration, bool releaseOnDispose = true)
```

AST · строки 75–84

```
77 Если await _database.StringSetAsync(_key, RedisValue.EmptyString, duration, When.NotExists)
79   Записывает в _cancellationSource значение new CancellationTokenSource()
80   Записывает в _backgroundTask значение Task.Run(() => RenewAsync(duration, releaseOnDispose, _cancellationSource.Token))
81   Возвращает true
83 Возвращает false
```

<a id="sym-16253"></a>

## RenewAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisLock.cs, строка 93 · method

```
RenewAsync(TimeSpan duration, bool releaseOnDispose, CancellationToken cancellationToken)
```

AST · строки 93–118

```
95 Объявляет — Stopwatch timer = Stopwatch.StartNew();
96 Цикл — for (; ; )
98   Операция — await Task.Delay(duration / 2, cancellationToken).ContinueWith(x => { }, CancellationToken.None, TaskContinuationOptions.None, TaskScheduler.Default)
100   Если cancellationToken.IsCancellationRequested
102     Вызывает timer.Stop()
103     Если releaseOnDispose || timer.Elapsed > duration
105       Операция — await _database.StringSetAsync(_key, RedisValue.Null)
108     Иначе
109       Операция — await _database.StringSetAsync(_key, RedisValue.EmptyString, duration - timer.Elapsed, When.Exists)
111     Выходит из ближайшего цикла или switch — break;
113   Если !await _database.StringSetAsync(_key, RedisValue.EmptyString, duration, When.Exists)
115     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-16254"></a>

## RedisLock

Source/Programs/Shared/EpicGames.Redis/Utility/RedisLock.cs, строка 133 · method

```
RedisLock(IDatabase database, RedisKey baseKey, T value)
```

Границы Ctags · строки 133–136

```
135 Пустое тело функции.
```

<a id="sym-16255"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisQueue.cs, строка 22 · method

```
CreateAsync(IConnectionMultiplexer multiplexer, RedisKey queueKey, RedisChannel eventChannel, CancellationToken cancellationToken = default)
```

AST · строки 22–26

```
24 Объявляет — RedisEvent asyncEvent = await RedisEvent.CreateAsync(multiplexer, eventChannel, cancellationToken);
25 Возвращает new RedisQueue<T>(multiplexer, asyncEvent, new RedisListKey<T>(queueKey))
```

<a id="sym-16256"></a>

## RedisQueue

Source/Programs/Shared/EpicGames.Redis/Utility/RedisQueue.cs, строка 39 · method

```
RedisQueue(IConnectionMultiplexer multiplexer, RedisEvent asyncEvent, RedisListKey<T> listKey)
```

Границы Ctags · строки 39–44

```
41 Записывает в _multiplexer значение multiplexer
42 Записывает в _asyncEvent значение asyncEvent
43 Записывает в _listKey значение listKey
```

<a id="sym-16257"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisQueue.cs, строка 47 · method

```
DisposeAsync()
```

AST · строки 47–48

```
48 Результат выражения — _asyncEvent.DisposeAsync()
```

<a id="sym-16258"></a>

## PushAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisQueue.cs, строка 55 · method

```
PushAsync(T item, CommandFlags flags = CommandFlags.None)
```

AST · строки 55–60

```
57 Объявляет — IDatabase database = _multiplexer.GetDatabase();
58 Операция — await database.ListRightPushAsync(_listKey, item, flags: flags)
59 Вызывает _asyncEvent.Pulse()
```

<a id="sym-16259"></a>

## TryPopAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisQueue.cs, строка 65 · method

```
TryPopAsync(CancellationToken cancellationToken = default)
```

AST · строки 65–71

```
67 Записывает в _ значение cancellationToken
69 Объявляет — IDatabase database = _multiplexer.GetDatabase();
70 Возвращает await database.ListLeftPopAsync(_listKey)
```

<a id="sym-16260"></a>

## WaitForDataAsync

Source/Programs/Shared/EpicGames.Redis/Utility/RedisQueue.cs, строка 77 · method

```
WaitForDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 77–86

```
79 Объявляет — Task task = _asyncEvent.Task;
81 Объявляет — IDatabase database = _multiplexer.GetDatabase();
82 Если await database.ListLengthAsync(_listKey) == 0
84   Операция — await task.WaitAsync(cancellationToken)
```

<a id="sym-16261"></a>

## CbBinaryAttachmentMultiSegment

Source/Programs/Shared/EpicGames.Serialization.Tests/CbFieldTests.cs, строка 21 · method

```
CbBinaryAttachmentMultiSegment(int splitPoint)
```

AST · строки 21–32

```
23 Объявляет — CbBinaryAttachment expected = s_testHash;
24 Объявляет — string json = $"\"{s_testHash}\"";
25 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(json);
26 Объявляет — ReadOnlySequence<byte> sequence = ReadOnlySequence.Create<byte>([bytes.AsMemory(0, splitPoint), bytes.AsMemory(splitPoint)]);
28 Объявляет — Utf8JsonReader reader = new(sequence);
29 Вызывает reader.Read()
30 Объявляет — CbBinaryAttachment result = JsonSerializer.Deserialize<CbBinaryAttachment>(ref reader);
31 Вызывает Assert.AreEqual(expected, result)
```

<a id="sym-16262"></a>

## CbObjectAttachmentMultiSegment

Source/Programs/Shared/EpicGames.Serialization.Tests/CbFieldTests.cs, строка 38 · method

```
CbObjectAttachmentMultiSegment(int splitPoint)
```

AST · строки 38–49

```
40 Объявляет — CbObjectAttachment expected = s_testHash;
41 Объявляет — string json = $"\"{s_testHash}\"";
42 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(json);
43 Объявляет — ReadOnlySequence<byte> sequence = ReadOnlySequence.Create<byte>([bytes.AsMemory(0, splitPoint), bytes.AsMemory(splitPoint)]);
45 Объявляет — Utf8JsonReader reader = new(sequence);
46 Вызывает reader.Read()
47 Объявляет — CbObjectAttachment result = JsonSerializer.Deserialize<CbObjectAttachment>(ref reader);
48 Вызывает Assert.AreEqual(expected, result)
```

<a id="sym-16263"></a>

## RoundTripAsync

Source/Programs/Shared/EpicGames.Serialization.Tests/CbPackageTests.cs, строка 33 · method

```
RoundTripAsync()
```

AST · строки 33–56

```
35 Объявляет — TestObject root = new() { };
39 Объявляет — CbObject rootObject = CbSerializer.Serialize(root);
40 Объявляет — IoHash rootHash = IoHash.Compute(rootObject.GetView().Span);
42 Объявляет — using CbPackageBuilder builder = new();
43 Вызывает builder.AddAttachment(rootHash, CbPackageAttachmentFlags.IsObject, rootObject.GetView().ToArray())
44 Объявляет — byte[] bytes = await builder.ToByteArrayAsync();
46 Объявляет — await using MemoryStream ms = new(bytes);
47 Объявляет — CbPackageReader reader = await CbPackageReader.CreateAsync(ms);
49 Вызывает Assert.AreEqual(rootHash, reader.RootHash)
50 Вызывает Assert.AreEqual(rootObject, reader.RootObject)
52 Перебор — await foreach ((CbPackageAttachmentEntry, byte[]) _ in reader.IterateAttachmentsAsync())
54   Вызывает Assert.Fail("No Attachments expected")
```

<a id="sym-16264"></a>

## RoundTripComplexAsync

Source/Programs/Shared/EpicGames.Serialization.Tests/CbPackageTests.cs, строка 59 · method

```
RoundTripComplexAsync()
```

AST · строки 59–112

```
61 Объявляет — byte[] blob = Encoding.UTF8.GetBytes("This is blob contents");
62 Объявляет — IoHash blobHash = IoHash.Compute(blob);
64 Объявляет — SimpleObject simple = new();
65 Объявляет — CbObject simpleObject = CbSerializer.Serialize(simple);
66 Объявляет — IoHash simpleHash = IoHash.Compute(simpleObject.GetView().Span);
68 Объявляет — TestObject root = new() { BinaryAttachment = blobHash, ObjectAttachment = simpleHash, };
73 Объявляет — CbObject rootObject = CbSerializer.Serialize(root);
74 Объявляет — IoHash rootHash = IoHash.Compute(rootObject.GetView().Span);
76 Объявляет — using CbPackageBuilder builder = new();
77 Вызывает builder.AddAttachment(rootHash, CbPackageAttachmentFlags.IsObject, rootObject.GetView().ToArray())
78 Вызывает builder.AddAttachment(simpleHash, CbPackageAttachmentFlags.IsObject, simpleObject.GetView().ToArray())
79 Вызывает builder.AddAttachment(blobHash, 0, blob)
81 Объявляет — byte[] bytes = await builder.ToByteArrayAsync();
83 Объявляет — await using MemoryStream ms = new(bytes);
84 Объявляет — CbPackageReader reader = await CbPackageReader.CreateAsync(ms);
86 Вызывает Assert.AreEqual(rootHash, reader.RootHash)
87 Вызывает Assert.AreEqual(rootObject, reader.RootObject)
89 Объявляет — int countOfAttachments = 0;
90 Перебор — await foreach ((CbPackageAttachmentEntry entry, byte[] attachmentBytes) in reader.IterateAttachmentsAsync())
92   Операция — countOfAttachments++
93   Если entry.AttachmentHash == blobHash
95     Вызывает Assert.AreEqual((ulong)blob.Length, entry.PayloadSize)
96     Вызывает CollectionAssert.AreEqual(blob, attachmentBytes)
97     Переходит к следующей итерации — continue;
100   Если entry.AttachmentHash == simpleHash
102     Вызывает Assert.AreEqual((ulong)simpleObject.GetView().Length, entry.PayloadSize)
104     Объявляет — CbObject roundTrippedObject = new(attachmentBytes);
105     Вызывает Assert.AreEqual(simpleObject, roundTrippedObject)
106     Переходит к следующей итерации — continue;
109   Вызывает Assert.Fail($"Unknown attachment {entry.AttachmentHash}")
111 Вызывает Assert.AreEqual(2, countOfAttachments)
```

<a id="sym-16265"></a>

## ReadNoAttachmentsAsync

Source/Programs/Shared/EpicGames.Serialization.Tests/CbPackageTests.cs, строка 115 · method

```
ReadNoAttachmentsAsync()
```

AST · строки 115–134

```
117 Объявляет — using CbPackageBuilder packageBuilder = new();
118 Объявляет — SimpleObject simple = new();
119 Объявляет — CbObject simpleObject = CbSerializer.Serialize(simple);
120 Объявляет — IoHash simpleHash = IoHash.Compute(simpleObject.GetView().Span);
121 Вызывает packageBuilder.AddAttachment(simpleHash, CbPackageAttachmentFlags.IsObject, simpleObject.GetView().ToArray())
123 Объявляет — byte[] buf = await packageBuilder.ToByteArrayAsync();
124 Объявляет — await using MemoryStream ms = new(buf);
126 Защищённый блок — try
128   Операция — await CbPackageReader.CreateAsync(ms)
129   Вызывает Assert.Fail("Exception should be thrown")
131   Обработчик исключения — catch (Exception)
```

<a id="sym-16266"></a>

## EmptyObject

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 16 · method

```
EmptyObject()
```

AST · строки 16–26

```
18 Объявляет — CbWriter writer = new();
19 Вызывает writer.BeginObject()
20 Вызывает writer.EndObject()
22 Объявляет — byte[] data = writer.ToByteArray();
23 Вызывает Assert.AreEqual(2, data.Length)
24 Вызывает Assert.AreEqual((byte)CbFieldType.Object, data[0])
25 Вызывает Assert.AreEqual(0, data[1])
```

<a id="sym-16267"></a>

## EmptyArray

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 29 · method

```
EmptyArray()
```

AST · строки 29–40

```
31 Объявляет — CbWriter writer = new();
32 Вызывает writer.BeginArray()
33 Вызывает writer.EndArray()
35 Объявляет — byte[] data = writer.ToByteArray();
36 Вызывает Assert.AreEqual(3, data.Length)
37 Вызывает Assert.AreEqual((byte)CbFieldType.Array, data[0])
38 Вызывает Assert.AreEqual(1, data[1])
39 Вызывает Assert.AreEqual(0, data[2])
```

<a id="sym-16268"></a>

## Object

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 43 · method

```
Object()
```

AST · строки 43–71

```
45 Объявляет — CbWriter writer = new();
46 Вызывает writer.BeginObject()
47 Вызывает writer.WriteInteger("a", 1)
48 Вызывает writer.WriteInteger("b", 2)
49 Вызывает writer.WriteInteger("c", 3)
50 Вызывает writer.EndArray()
52 Объявляет — byte[] data = writer.ToByteArray();
53 Вызывает Assert.AreEqual(14, data.Length)
54 Вызывает Assert.AreEqual((byte)CbFieldType.Object, data[0])
55 Вызывает Assert.AreEqual(12, data[1])
57 Вызывает Assert.AreEqual((byte)(CbFieldType.IntegerPositive | CbFieldType.HasFieldName), data[2])
58 Вызывает Assert.AreEqual(1, data[3])
59 Вызывает Assert.AreEqual((byte)'a', data[4])
60 Вызывает Assert.AreEqual(1, data[5])
62 Вызывает Assert.AreEqual((byte)(CbFieldType.IntegerPositive | CbFieldType.HasFieldName), data[6])
63 Вызывает Assert.AreEqual(1, data[7])
64 Вызывает Assert.AreEqual((byte)'b', data[8])
65 Вызывает Assert.AreEqual(2, data[9])
67 Вызывает Assert.AreEqual((byte)(CbFieldType.IntegerPositive | CbFieldType.HasFieldName), data[10])
68 Вызывает Assert.AreEqual(1, data[11])
69 Вызывает Assert.AreEqual((byte)'c', data[12])
70 Вызывает Assert.AreEqual(3, data[13])
```

<a id="sym-16269"></a>

## Array

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 74 · method

```
Array()
```

AST · строки 74–94

```
76 Объявляет — CbWriter writer = new();
77 Вызывает writer.BeginArray()
78 Вызывает writer.WriteIntegerValue(1)
79 Вызывает writer.WriteIntegerValue(2)
80 Вызывает writer.WriteIntegerValue(3)
81 Вызывает writer.EndArray()
83 Объявляет — byte[] data = writer.ToByteArray();
84 Вызывает Assert.AreEqual(9, data.Length)
85 Вызывает Assert.AreEqual((byte)CbFieldType.Array, data[0])
86 Вызывает Assert.AreEqual(7, data[1])
87 Вызывает Assert.AreEqual(3, data[2])
88 Вызывает Assert.AreEqual((byte)CbFieldType.IntegerPositive, data[3])
89 Вызывает Assert.AreEqual(1, data[4])
90 Вызывает Assert.AreEqual((byte)CbFieldType.IntegerPositive, data[5])
91 Вызывает Assert.AreEqual(2, data[6])
92 Вызывает Assert.AreEqual((byte)CbFieldType.IntegerPositive, data[7])
93 Вызывает Assert.AreEqual(3, data[8])
```

<a id="sym-16270"></a>

## UniformArray

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 97 · method

```
UniformArray()
```

AST · строки 97–115

```
99 Объявляет — CbWriter writer = new();
100 Вызывает writer.BeginUniformArray(CbFieldType.IntegerPositive)
101 Вызывает writer.WriteIntegerValue(1)
102 Вызывает writer.WriteIntegerValue(2)
103 Вызывает writer.WriteIntegerValue(3)
104 Вызывает writer.EndArray()
106 Объявляет — byte[] data = writer.ToByteArray();
107 Вызывает Assert.AreEqual(7, data.Length)
108 Вызывает Assert.AreEqual((byte)CbFieldType.UniformArray, data[0])
109 Вызывает Assert.AreEqual(5, data[1])
110 Вызывает Assert.AreEqual(3, data[2])
111 Вызывает Assert.AreEqual((byte)CbFieldType.IntegerPositive, data[3])
112 Вызывает Assert.AreEqual(1, data[4])
113 Вызывает Assert.AreEqual(2, data[5])
114 Вызывает Assert.AreEqual(3, data[6])
```

<a id="sym-16271"></a>

## NestedArray

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 118 · method

```
NestedArray()
```

AST · строки 118–140

```
120 Объявляет — CbWriter writer = new();
121 Вызывает writer.BeginObject()
122 Вызывает writer.BeginArray("a")
123 Вызывает writer.WriteIntegerValue(1)
124 Вызывает writer.EndArray()
125 Вызывает writer.EndObject()
127 Объявляет — byte[] data = writer.ToByteArray();
128 Вызывает Assert.AreEqual(9, data.Length)
129 Вызывает Assert.AreEqual((byte)CbFieldType.Object, data[0])
130 Вызывает Assert.AreEqual(7, data[1])
132 Вызывает Assert.AreEqual((byte)(CbFieldType.Array | CbFieldType.HasFieldName), data[2])
133 Вызывает Assert.AreEqual(1, data[3])
134 Вызывает Assert.AreEqual((byte)'a', data[4])
135 Вызывает Assert.AreEqual(3, data[5])
136 Вызывает Assert.AreEqual(1, data[6])
138 Вызывает Assert.AreEqual((byte)CbFieldType.IntegerPositive, data[7])
139 Вызывает Assert.AreEqual(1, data[8])
```

<a id="sym-16272"></a>

## RawData

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 143 · method

```
RawData()
```

AST · строки 143–166

```
145 Объявляет — byte[] test = [1, 2, 3, 4];
147 Объявляет — CbWriter writer = new();
148 Вызывает writer.BeginObject()
149 Вызывает writer.WriteBinaryReference("a", test)
150 Вызывает writer.EndObject()
152 Объявляет — byte[] data = writer.ToByteArray();
153 Вызывает Assert.AreEqual(10, data.Length)
154 Вызывает Assert.AreEqual((byte)CbFieldType.Object, data[0])
155 Вызывает Assert.AreEqual(8, data[1])
157 Вызывает Assert.AreEqual((byte)(CbFieldType.Binary | CbFieldType.HasFieldName), data[2])
158 Вызывает Assert.AreEqual(1, data[3])
159 Вызывает Assert.AreEqual((byte)'a', data[4])
160 Вызывает Assert.AreEqual(4, data[5])
162 Вызывает Assert.AreEqual(1, data[6])
163 Вызывает Assert.AreEqual(2, data[7])
164 Вызывает Assert.AreEqual(3, data[8])
165 Вызывает Assert.AreEqual(4, data[9])
```

<a id="sym-16273"></a>

## UniformArrayOfArrays

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 169 · method

```
UniformArrayOfArrays()
```

AST · строки 169–189

```
171 Объявляет — CbWriter writer = new();
172 Вызывает writer.BeginUniformArray(CbFieldType.Array)
173 Вызывает writer.BeginArray()
174 Вызывает writer.WriteNullValue()
175 Вызывает writer.EndArray()
176 Вызывает writer.EndUniformArray()
178 Объявляет — byte[] data = writer.ToByteArray();
179 Вызывает Assert.AreEqual(7, data.Length)
180 Вызывает Assert.AreEqual((byte)CbFieldType.UniformArray, data[0])
181 Вызывает Assert.AreEqual(5, data[1])
182 Вызывает Assert.AreEqual(1, data[2])
184 Вызывает Assert.AreEqual((byte)CbFieldType.Array, data[3])
185 Вызывает Assert.AreEqual(2, data[4])
186 Вызывает Assert.AreEqual(1, data[5])
188 Вызывает Assert.AreEqual((byte)CbFieldType.Null, data[6])
```

<a id="sym-16274"></a>

## Attachments

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 201 · method

```
Attachments()
```

AST · строки 201–227

```
203 Объявляет — List<IoHash> objHashes = [.. Enumerable.Range(0, 5).Select(x => IoHash.Compute(Encoding.UTF8.GetBytes($"obj{x}")))];
204 Объявляет — List<IoHash> binHashes = [.. Enumerable.Range(0, 5).Select(x => IoHash.Compute(Encoding.UTF8.GetBytes($"bin{x}")))];
206 Объявляет — CbWriter writer = new();
207 Вызывает writer.BeginObject()
208 Вызывает writer.BeginUniformArray("obj", CbFieldType.ObjectAttachment)
209 Цикл — for (int idx = 0; idx < 5; idx++)
211   Вызывает writer.WriteObjectAttachmentValue(objHashes[idx])
213 Вызывает writer.EndUniformArray()
214 Вызывает writer.BeginArray("bin")
215 Цикл — for (int idx = 0; idx < 5; idx++)
217   Вызывает writer.WriteBinaryAttachmentValue(binHashes[idx])
219 Вызывает writer.EndArray()
220 Вызывает writer.EndObject()
222 Объявляет — byte[] data = writer.ToByteArray();
224 Объявляет — TestObj obj = CbSerializer.Deserialize<TestObj>(data);
225 Вызывает Assert.IsTrue(obj.ObjectAttachments.Select(x => x.Hash).SequenceEqual(objHashes))
226 Вызывает Assert.IsTrue(obj.BinaryAttachments.Select(x => x.Hash).SequenceEqual(binHashes))
```

<a id="sym-16275"></a>

## EmbeddedObject

Source/Programs/Shared/EpicGames.Serialization.Tests/CbWriterTests.cs, строка 230 · method

```
EmbeddedObject()
```

AST · строки 230–251

```
233 Объявляет — CbObject obj;
235 Объявляет — CbWriter writer = new();
236 Вызывает writer.BeginObject()
237 Вызывает writer.EndObject()
238 Записывает в obj значение writer.ToObject()
243 Объявляет — CbWriter writer = new();
244 Вызывает writer.WriteObject(obj)
246 Объявляет — byte[] data = writer.ToByteArray();
247 Вызывает Assert.AreEqual(2, data.Length)
248 Вызывает Assert.AreEqual((byte)CbFieldType.Object, data[0])
249 Вызывает Assert.AreEqual(0, data[1])
```

<a id="sym-16276"></a>

## CbFieldAccessors

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 13 · method

```
CbFieldAccessors(object defaultValue, Func<CbField, bool> isType, Func<CbField, object> asType, Func<CbField, object, object> asTypeWithDefault)
```

Границы Ctags · строки 13–35

```
15 Объявляет — public object _defaultValue = defaultValue;
16 Объявляет — public Func<CbField, bool> _isType = isType;
17 Объявляет — public Func<CbField, object> _asType = asType;
18 Объявляет — public Func<CbField, object, object> _asTypeWithDefault = asTypeWithDefault;
19 Объявляет — public Func<object, object, bool> _comparer = (x, y) => x.Equals(y);
21 Вложенное определение — public static CbFieldAccessors FromStruct<T>(Func<CbField, bool> isType, Func<CbField, T, object> asTypeWithDefault) where T : struct
26 Вложенное определение — public static CbFieldAccessors FromStruct<T>(T @default, Func<CbField, bool> isType, Func<CbField, T, object> asTypeWithDefault) where T : struct
31 Вложенное определение — public static CbFieldAccessors FromStruct<T>(Func<CbField, bool> isType, Func<CbField, T, object> asTypeWithDefault, Func<T, T, bool> comparer) where T : struct
```

<a id="sym-16277"></a>

## TestField

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 59 · method

```
TestField(CbFieldType fieldType, CbField field, object? expectedValue = null, object? defaultValue = null, CbFieldError expectedError = CbFieldError.None, CbFieldAccessors? accessors = null)
```

AST · строки 59–77

```
61 Обновляет accessors операцией ??= с _typeAccessors[fieldType]
62 Обновляет expectedValue операцией ??= с accessors._defaultValue
63 Обновляет defaultValue операцией ??= с accessors._defaultValue
65 Вызывает Assert.AreEqual(accessors._isType(field), expectedError != CbFieldError.TypeError)
66 Если expectedError == CbFieldError.None && !field.IsBool()
68   Вызывает Assert.IsFalse(field.AsBool())
69   Вызывает Assert.IsTrue(field.HasError())
70   Вызывает Assert.AreEqual(CbFieldError.TypeError, field.GetError())
73 Объявляет — object value = accessors._asTypeWithDefault(field, defaultValue);
74 Вызывает Assert.IsTrue(accessors._comparer(accessors._asTypeWithDefault(field, defaultValue), expectedValue))
75 Вызывает Assert.AreEqual(field.HasError(), expectedError != CbFieldError.None)
76 Вызывает Assert.AreEqual(expectedError, field.GetError())
```

<a id="sym-16278"></a>

## TestField

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 79 · method

```
TestField(CbFieldType fieldType, byte[] payload, object? expectedValue = null, object? defaultValue = null, CbFieldError expectedError = CbFieldError.None, CbFieldAccessors? accessors = null)
```

AST · строки 79–87

```
81 Объявляет — CbField field = new(payload, fieldType);
82 Вызывает Assert.AreEqual(field.GetSize(), payload.Length + (CbFieldUtils.HasFieldType(fieldType) ? 0 : 1))
83 Вызывает Assert.IsTrue(field.HasValue())
84 Вызывает Assert.IsFalse(field.HasError())
85 Вызывает Assert.AreEqual(CbFieldError.None, field.GetError())
86 Вызывает TestField(fieldType, field, expectedValue, defaultValue, expectedError, accessors)
```

<a id="sym-16279"></a>

## TestFieldError

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 89 · method

```
TestFieldError(CbFieldType fieldType, CbField field, CbFieldError expectedError, object? expectedValue = null, CbFieldAccessors? accessors = null)
```

AST · строки 89–92

```
91 Вызывает TestField(fieldType, field, expectedValue, expectedValue, expectedError, accessors)
```

<a id="sym-16280"></a>

## TestFieldError

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 94 · method

```
TestFieldError(CbFieldType fieldType, ReadOnlyMemory<byte> payload, CbFieldError expectedError, object? expectedValue = null, CbFieldAccessors? accessors = null)
```

AST · строки 94–98

```
96 Объявляет — CbField field = new(payload, fieldType);
97 Вызывает TestFieldError(fieldType, field, expectedError, expectedValue, accessors)
```

<a id="sym-16281"></a>

## CbFieldNoneTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 101 · method

```
CbFieldNoneTest()
```

AST · строки 101–194

```
105 Объявляет — CbField defaultField = new();
106 Вызывает Assert.IsFalse(defaultField.HasName())
107 Вызывает Assert.IsFalse(defaultField.HasValue())
108 Вызывает Assert.IsFalse(defaultField.HasError())
109 Вызывает Assert.IsTrue(defaultField.GetError() == CbFieldError.None)
110 Вызывает Assert.AreEqual(1, defaultField.GetSize())
111 Вызывает Assert.AreEqual(0, defaultField.GetName().Length)
112 Вызывает Assert.IsFalse(defaultField.HasName())
113 Вызывает Assert.IsFalse(defaultField.HasValue())
114 Вызывает Assert.IsFalse(defaultField.HasError())
115 Вызывает Assert.AreEqual(CbFieldError.None, defaultField.GetError())
116 Вызывает Assert.AreEqual(defaultField.GetHash(), Blake3Hash.Compute([(byte)CbFieldType.None]))
117 Вызывает Assert.IsFalse(defaultField.TryGetView(out _))
122 Объявляет — CbField noneField = new(ReadOnlyMemory<byte>.Empty, CbFieldType.None);
123 Вызывает Assert.AreEqual(1, noneField.GetSize())
124 Вызывает Assert.AreEqual(0, noneField.GetName().Length)
125 Вызывает Assert.IsFalse(noneField.HasName())
126 Вызывает Assert.IsFalse(noneField.HasValue())
127 Вызывает Assert.IsFalse(noneField.HasError())
128 Вызывает Assert.AreEqual(CbFieldError.None, noneField.GetError())
129 Вызывает Assert.AreEqual(noneField.GetHash(), new CbField().GetHash())
130 Вызывает Assert.IsFalse(noneField.TryGetView(out _))
135 Объявляет — CbFieldType fieldType = CbFieldType.None | CbFieldType.HasFieldName;
136 Объявляет — byte[] noneBytes = [(byte)fieldType, 4, (byte)'N', (byte)'a', (byte)'m', (byte)'e'];
137 Объявляет — CbField noneField = new(noneBytes);
138 Вызывает Assert.AreEqual(noneField.GetSize(), noneBytes.Length)
139 Вызывает Assert.AreEqual(noneField.GetName(), new Utf8String("Name"))
140 Вызывает Assert.IsTrue(noneField.HasName())
141 Вызывает Assert.IsFalse(noneField.HasValue())
142 Вызывает Assert.AreEqual(noneField.GetHash(), Blake3Hash.Compute(noneBytes))
143 Объявляет — ReadOnlyMemory<byte> view;
144 Вызывает Assert.IsTrue(noneField.TryGetView(out view) && view.Span.SequenceEqual(noneBytes))
146 Объявляет — byte[] copyBytes = new byte[noneBytes.Length];
147 Вызывает noneField.CopyTo(copyBytes)
148 Вызывает Assert.IsTrue(noneBytes.AsSpan().SequenceEqual(copyBytes))
153 Объявляет — CbFieldType fieldType = CbFieldType.None;
154 Объявляет — byte[] noneBytes = [(byte)fieldType];
155 Объявляет — CbField noneField = new(noneBytes);
156 Вызывает Assert.AreEqual(noneField.GetSize(), noneBytes.Length)
157 Вызывает Assert.AreEqual(0, noneField.GetName().Length)
158 Вызывает Assert.IsFalse(noneField.HasName())
159 Вызывает Assert.IsFalse(noneField.HasValue())
160 Вызывает Assert.AreEqual(noneField.GetHash(), new CbField().GetHash())
161 Объявляет — ReadOnlyMemory<byte> view;
162 Вызывает Assert.IsTrue(noneField.TryGetView(out view) && view.Span.SequenceEqual(noneBytes))
167 Объявляет — CbFieldType fieldType = CbFieldType.None | CbFieldType.HasFieldName;
168 Объявляет — byte[] noneBytes = [(byte)fieldType, 4, (byte)'N', (byte)'a', (byte)'m', (byte)'e'];
169 Объявляет — CbField noneField = new(noneBytes.AsMemory(1), fieldType);
170 Вызывает Assert.AreEqual(noneField.GetSize(), noneBytes.Length)
171 Вызывает Assert.AreEqual(noneField.GetName(), new Utf8String("Name"))
172 Вызывает Assert.IsTrue(noneField.HasName())
173 Вызывает Assert.IsFalse(noneField.HasValue())
174 Вызывает Assert.AreEqual(noneField.GetHash(), Blake3Hash.Compute(noneBytes))
175 Вызывает Assert.IsFalse(noneField.TryGetView(out _))
177 Объявляет — byte[] copyBytes = new byte[noneBytes.Length];
178 Вызывает noneField.CopyTo(copyBytes)
179 Вызывает Assert.IsTrue(noneBytes.AsSpan().SequenceEqual(copyBytes))
184 Объявляет — CbFieldType fieldType = CbFieldType.None | CbFieldType.HasFieldName;
185 Объявляет — byte[] noneBytes = [(byte)fieldType, 0];
186 Объявляет — CbField noneField = new(noneBytes.AsMemory(1), fieldType);
187 Вызывает Assert.AreEqual(noneBytes.Length, noneField.GetSize())
188 Вызывает Assert.AreEqual(Utf8String.Empty, noneField.GetName())
189 Вызывает Assert.IsTrue(noneField.HasName())
190 Вызывает Assert.IsFalse(noneField.HasValue())
191 Вызывает Assert.AreEqual(noneField.GetHash(), Blake3Hash.Compute(noneBytes))
192 Вызывает Assert.IsFalse(noneField.TryGetView(out _))
```

<a id="sym-16282"></a>

## CbFieldNullTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 197 · method

```
CbFieldNullTest()
```

AST · строки 197–215

```
201 Объявляет — CbField nullField = new(ReadOnlyMemory<byte>.Empty, CbFieldType.Null);
202 Вызывает Assert.AreEqual(1, nullField.GetSize())
203 Вызывает Assert.IsTrue(nullField.IsNull())
204 Вызывает Assert.IsTrue(nullField.HasValue())
205 Вызывает Assert.IsFalse(nullField.HasError())
206 Вызывает Assert.AreEqual(CbFieldError.None, nullField.GetError())
207 Вызывает Assert.AreEqual(nullField.GetHash(), Blake3Hash.Compute([(byte)CbFieldType.Null]))
212 Объявляет — CbField field = new();
213 Вызывает Assert.IsFalse(field.IsNull())
```

<a id="sym-16283"></a>

## CbFieldObjectTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 218 · method

```
CbFieldObjectTest()
```

AST · строки 218–359

```
220 Вложенное определение — static void TestIntObject(CbObject obj, int expectedNum, int expectedPayloadSize)
235 Вызывает TestField(CbFieldType.Object, new byte[1])
239 Объявляет — CbObject obj = CbObject.Empty;
240 Вызывает TestIntObject(obj, 0, 1)
243 Вызывает Assert.IsFalse(obj.Find("Field").HasValue())
244 Вызывает Assert.IsFalse(obj.FindIgnoreCase("Field").HasValue())
245 Вызывает Assert.IsFalse(obj["Field"].HasValue())
248 Объявляет — CbFieldIterator it = obj.CreateIterator();
249 Вызывает Assert.IsFalse((bool)it)
250 Вызывает Assert.IsTrue(!it)
251 Цикл — for (int count = 16; count > 0; --count)
253   Операция — ++it
254   Вызывает it.Current.AsInt32()
256 Вызывает Assert.IsFalse((bool)it)
257 Вызывает Assert.IsTrue(!it)
262 Объявляет — byte intType = (byte)(CbFieldType.HasFieldName | CbFieldType.IntegerPositive);
263 Объявляет — byte[] payload = [12, intType, 1, (byte)'A', 1, intType, 1, (byte)'B', 2, intType, 1, (byte)'C', 3];
264 Объявляет — CbField field = new(payload, CbFieldType.Object);
265 Вызывает TestField(CbFieldType.Object, field, new CbObject(payload, CbFieldType.Object))
266 Объявляет — CbObject @object = CbObject.Clone(field.AsObject());
267 Вызывает TestIntObject(@object, 3, payload.Length)
268 Вызывает TestIntObject(field.AsObject(), 3, payload.Length)
269 Вызывает Assert.IsTrue(@object.Equals(field.AsObject()))
270 Вызывает Assert.AreEqual(2, @object.Find("B").AsInt32())
271 Вызывает Assert.AreEqual(4, @object.Find("b").AsInt32(4))
272 Вызывает Assert.AreEqual(2, @object.FindIgnoreCase("B").AsInt32())
273 Вызывает Assert.AreEqual(2, @object.FindIgnoreCase("b").AsInt32())
274 Вызывает Assert.AreEqual(2, @object["B"].AsInt32())
275 Вызывает Assert.AreEqual(4, @object["b"].AsInt32(4))
280 Объявляет — byte intType = (byte)(CbFieldType.HasFieldName | CbFieldType.IntegerPositive);
281 Объявляет — byte[] payload = [10, intType, 1, (byte)'A', 1, 1, (byte)'B', 2, 1, (byte)'C', 3];
282 Объявляет — CbField field = new(payload, CbFieldType.UniformObject);
283 Вызывает TestField(CbFieldType.UniformObject, field, new CbObject(payload, CbFieldType.UniformObject))
284 Объявляет — CbObject @object = CbObject.Clone(field.AsObject());
285 Вызывает TestIntObject(@object, 3, payload.Length)
286 Вызывает TestIntObject(field.AsObject(), 3, payload.Length)
287 Вызывает Assert.IsTrue(@object.Equals(field.AsObject()))
288 Вызывает Assert.AreEqual(2, @object.Find("B").AsInt32())
289 Вызывает Assert.AreEqual(2, @object.Find("B").AsInt32())
290 Вызывает Assert.AreEqual(4, @object.Find("b").AsInt32(4))
291 Вызывает Assert.AreEqual(4, @object.Find("b").AsInt32(4))
292 Вызывает Assert.AreEqual(2, @object.FindIgnoreCase("B").AsInt32())
293 Вызывает Assert.AreEqual(2, @object.FindIgnoreCase("B").AsInt32())
294 Вызывает Assert.AreEqual(2, @object.FindIgnoreCase("b").AsInt32())
295 Вызывает Assert.AreEqual(2, @object.FindIgnoreCase("b").AsInt32())
296 Вызывает Assert.AreEqual(2, @object["B"].AsInt32())
297 Вызывает Assert.AreEqual(4, @object["b"].AsInt32(4))
300 Объявляет — byte[] namedPayload = [1, (byte)'O', 10, intType, 1, (byte)'A', 1, 1, (byte)'B', 2, 1, (byte)'C', 3];
301 Объявляет — CbField namedField = new(namedPayload, CbFieldType.UniformObject | CbFieldType.HasFieldName);
302 Вызывает Assert.IsTrue(field.AsObject().Equals(namedField.AsObject()))
305 Объявляет — byte[] copyBytes = new byte[payload.Length + 1];
306 Вызывает field.AsObject().CopyTo(copyBytes)
307 Вызывает Assert.IsTrue(payload.AsSpan().SequenceEqual(copyBytes.AsSpan(1)))
308 Вызывает namedField.AsObject().CopyTo(copyBytes)
309 Вызывает Assert.IsTrue(payload.AsSpan().SequenceEqual(copyBytes.AsSpan(1)))
312 Вызывает Assert.IsFalse(field.AsObject().TryGetView(out _))
313 Вызывает Assert.IsFalse(namedField.AsObject().TryGetView(out _))
318 Объявляет — CbField field = CbField.Empty;
319 Вызывает TestFieldError(CbFieldType.Object, field, CbFieldError.TypeError)
320 Вызывает field.AsObject()
325 Объявляет — byte objectType = (byte)(CbFieldType.Object | CbFieldType.HasFieldName);
326 Объявляет — byte[] buffer = [objectType, 3, (byte)'K', (byte)'e', (byte)'y', 4, (byte)(CbFieldType.HasFieldName | CbFieldType.IntegerPositive), 1, (byte)'F', 8];
327 Объявляет — CbObject @object = new(buffer);
328 Вызывает Assert.AreEqual(6, @object.GetSize())
329 Объявляет — CbObject objectClone = CbObject.Clone(@object);
330 Вызывает Assert.AreEqual(6, objectClone.GetSize())
331 Вызывает Assert.IsTrue(@object.Equals(objectClone))
332 Вызывает Assert.AreEqual(objectClone.GetHash(), @object.GetHash())
333 Цикл — for (CbFieldIterator it = objectClone.CreateIterator(); it; ++it)
335   Объявляет — CbField field = it.Current;
336   Вызывает Assert.AreEqual(field.GetName(), new Utf8String("F"))
337   Вызывает Assert.AreEqual(8, field.AsInt32())
339 Цикл — for (CbFieldIterator it = objectClone.CreateIterator(), end = new(); it != end; ++it)
342 Перебор — foreach (CbField _ in objectClone)
349 Объявляет — int count = 0;
350 Объявляет — CbObject @object = CbObject.Empty;
351 Цикл — for (CbFieldIterator it = CbFieldIterator.MakeSingle(@object.AsField()); it; ++it)
353   Объявляет — CbField field = it.Current;
354   Вызывает Assert.IsTrue(field.IsObject())
355   Операция — ++count
357 Вызывает Assert.AreEqual(1, count)
```

<a id="sym-16284"></a>

## CbFieldArrayTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 361 · method

```
CbFieldArrayTest()
```

AST · строки 361–533

```
363 Вложенное определение — static void TestIntArray(CbArray array, int expectedNum, int expectedPayloadSize)
394 Вызывает TestField(CbFieldType.Array, [1, 0])
398 Объявляет — CbArray array = new();
399 Вызывает TestIntArray(array, 0, 2)
402 Объявляет — CbFieldIterator it = array.CreateIterator();
403 Вызывает Assert.IsFalse((bool)it)
404 Вызывает Assert.IsTrue(!it)
405 Цикл — for (int count = 16; count > 0; --count)
407   Операция — ++it
408   Вызывает it.Current.AsInt32()
410 Вызывает Assert.IsFalse((bool)it)
411 Вызывает Assert.IsTrue(!it)
416 Объявляет — byte intType = (byte)CbFieldType.IntegerPositive;
417 Объявляет — byte[] payload = [7, 3, intType, 1, intType, 2, intType, 3];
418 Объявляет — CbField field = new(payload, CbFieldType.Array);
419 Вызывает TestField(CbFieldType.Array, field, new CbArray(payload, CbFieldType.Array))
420 Объявляет — CbArray array = field.AsArray();
421 Вызывает TestIntArray(array, 3, payload.Length)
422 Вызывает TestIntArray(field.AsArray(), 3, payload.Length)
423 Вызывает Assert.IsTrue(array.Equals(field.AsArray()))
428 Объявляет — byte intType = (byte)(CbFieldType.IntegerPositive);
429 Объявляет — byte[] payload = [5, 3, intType, 1, 2, 3];
430 Объявляет — CbField field = new(payload, CbFieldType.UniformArray);
431 Вызывает TestField(CbFieldType.UniformArray, field, new CbArray(payload, CbFieldType.UniformArray))
432 Объявляет — CbArray array = field.AsArray();
433 Вызывает TestIntArray(array, 3, payload.Length)
434 Вызывает TestIntArray(field.AsArray(), 3, payload.Length)
435 Вызывает Assert.IsTrue(array.Equals(field.AsArray()))
440 Объявляет — byte[] namedPayload = [1, (byte)'A', 5, 3, intType, 1, 2, 3];
441 Объявляет — CbField namedField = new(namedPayload, CbFieldType.UniformArray | CbFieldType.HasFieldName);
442 Вызывает Assert.IsTrue(field.AsArray().Equals(namedField.AsArray()))
443 Вызывает Assert.IsTrue(field.Equals(field.AsArray().AsField()))
444 Вызывает Assert.IsTrue(namedField.Equals(namedField.AsArray().AsField()))
447 Объявляет — byte[] copyBytes = new byte[payload.Length + 1];
448 Вызывает field.AsArray().CopyTo(copyBytes)
449 Вызывает Assert.IsTrue(payload.AsSpan().SequenceEqual(copyBytes.AsSpan(1)))
450 Вызывает namedField.AsArray().CopyTo(copyBytes)
451 Вызывает Assert.IsTrue(payload.AsSpan().SequenceEqual(copyBytes.AsSpan(1)))
455 Вызывает Assert.IsFalse(field.AsArray().TryGetView(out _))
456 Вызывает Assert.IsFalse(namedField.AsArray().TryGetView(out _))
466 Объявляет — CbField field = new();
468 Вызывает field.AsArray()
473 Объявляет — byte arrayType = (byte)(CbFieldType.Array | CbFieldType.HasFieldName);
474 Объявляет — byte[] buffer = [arrayType, 3, (byte)'K', (byte)'e', (byte)'y', 3, 1, (byte)(CbFieldType.IntegerPositive), 8];
475 Объявляет — CbArray array = new(buffer);
476 Вызывает Assert.AreEqual(5, array.GetSize())
477 Объявляет — CbArray arrayClone = array;
478 Вызывает Assert.AreEqual(5, arrayClone.GetSize())
479 Вызывает Assert.IsTrue(array.Equals(arrayClone))
480 Вызывает Assert.AreEqual(arrayClone.GetHash(), array.GetHash())
481 Цикл — for (CbFieldIterator it = arrayClone.CreateIterator(); it; ++it)
483   Объявляет — CbField field = it.Current;
484   Вызывает Assert.AreEqual(8, field.AsInt32())
487 Цикл — for (CbFieldIterator it = arrayClone.CreateIterator(), end = new(); it != end; ++it)
490 Перебор — foreach (CbField _ in arrayClone)
495 Объявляет — byte[] copyBytes = new byte[5];
496 Вызывает array.CopyTo(copyBytes)
498 Вызывает arrayClone.CopyTo(copyBytes)
509 Объявляет — uint count = 0;
510 Объявляет — CbArray array = new();
511 Цикл — for (CbFieldIterator iter = CbFieldIterator.MakeSingle(array.AsField()); iter; ++iter)
513   Объявляет — CbField field = iter.Current;
514   Вызывает Assert.IsTrue(field.IsArray())
515   Операция — ++count
517 Вызывает Assert.AreEqual(1u, count)
522 Объявляет — uint count = 0;
523 Объявляет — CbArray array = new();
525 Цикл — for (CbFieldIterator iter = CbFieldIterator.MakeSingle(array.AsField()); iter; ++iter)
527   Объявляет — CbField field = iter.Current;
528   Вызывает Assert.IsTrue(field.IsArray())
529   Операция — ++count
531 Вызывает Assert.AreEqual(1u, count)
```

<a id="sym-16285"></a>

## CbFieldBinaryTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 536 · method

```
CbFieldBinaryTest()
```

AST · строки 536–563

```
539 Вызывает TestField(CbFieldType.Binary, [0])
543 Объявляет — byte[] payload = [3, 4, 5, 6];
544 Объявляет — CbField fieldView = new(payload, CbFieldType.Binary);
545 Вызывает TestField(CbFieldType.Binary, fieldView, (ReadOnlyMemory<byte>)payload.AsMemory(1, 3))
547 Объявляет — CbField field = fieldView;
548 Вызывает field.AsBinary()
556 Объявляет — CbField fieldView = new();
557 Объявляет — byte[] @default = [1, 2, 3];
558 Вызывает TestFieldError(CbFieldType.Binary, fieldView, CbFieldError.TypeError, (ReadOnlyMemory<byte>)@default)
```

<a id="sym-16286"></a>

## CbFieldStringTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 566 · method

```
CbFieldStringTest()
```

AST · строки 566–589

```
569 Вызывает TestField(CbFieldType.String, [0])
573 Объявляет — byte[] payload = [3, (byte)'A', (byte)'B', (byte)'C'];
574 Вызывает TestField(CbFieldType.String, payload, new Utf8String(payload.AsMemory(1, 3)))
579 Объявляет — byte[] payload = new byte[9];
580 Вызывает VarInt.WriteUnsigned(payload, (ulong)(1) << 31)
581 Вызывает TestFieldError(CbFieldType.String, payload, CbFieldError.RangeError, new Utf8String("ABC"))
586 Объявляет — CbField field = new();
587 Вызывает TestFieldError(CbFieldType.String, field, CbFieldError.TypeError, new Utf8String("ABC"))
```

<a id="sym-16287"></a>

## TestIntegerField

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 619 · method

```
TestIntegerField(CbFieldType fieldType, EIntType expectedMask, ulong magnitude)
```

AST · строки 619–650

```
621 Объявляет — byte[] payload = new byte[9];
622 Объявляет — ulong negative = (ulong)((byte)fieldType & 1);
623 Вызывает VarInt.WriteUnsigned(payload, magnitude - negative)
624 Объявляет — ulong defaultValue = 8;
625 Объявляет — ulong expectedValue = (negative != 0) ? (ulong)(-(long)(magnitude)) : magnitude;
626 Объявляет — CbField field = new(payload, fieldType);
628 Вызывает TestField(CbFieldType.IntegerNegative, field, (sbyte)(((expectedMask & EIntType.Int8) != 0) ? expectedValue : defaultValue), (sbyte)(defaultValue), ((expectedMask & EIntType.Int8) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<sbyte>(x => x.IsInteger(), (x, y) => x.AsInt8(y)))
631 Вызывает TestField(CbFieldType.IntegerNegative, field, (short)(((expectedMask & EIntType.Int16) != 0) ? expectedValue : defaultValue), (short)(defaultValue), ((expectedMask & EIntType.Int16) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<short>(x => x.IsInteger(), (x, y) => x.AsInt16(y)))
634 Вызывает TestField(CbFieldType.IntegerNegative, field, (int)(((expectedMask & EIntType.Int32) != 0) ? expectedValue : defaultValue), (int)(defaultValue), ((expectedMask & EIntType.Int32) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<int>(x => x.IsInteger(), (x, y) => x.AsInt32(y)))
637 Вызывает TestField(CbFieldType.IntegerNegative, field, (long)(((expectedMask & EIntType.Int64) != 0) ? expectedValue : defaultValue), (long)(defaultValue), ((expectedMask & EIntType.Int64) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<long>(x => x.IsInteger(), (x, y) => x.AsInt64(y)))
640 Вызывает TestField(CbFieldType.IntegerPositive, field, (byte)(((expectedMask & EIntType.UInt8) != 0) ? expectedValue : defaultValue), (byte)(defaultValue), ((expectedMask & EIntType.UInt8) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<byte>(x => x.IsInteger(), (x, y) => x.AsUInt8(y)))
643 Вызывает TestField(CbFieldType.IntegerPositive, field, (ushort)(((expectedMask & EIntType.UInt16) != 0) ? expectedValue : defaultValue), (ushort)(defaultValue), ((expectedMask & EIntType.UInt16) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<ushort>(x => x.IsInteger(), (x, y) => x.AsUInt16(y)))
646 Вызывает TestField(CbFieldType.IntegerPositive, field, (uint)(((expectedMask & EIntType.UInt32) != 0) ? expectedValue : defaultValue), (uint)(defaultValue), ((expectedMask & EIntType.UInt32) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<uint>(x => x.IsInteger(), (x, y) => x.AsUInt32(y)))
648 Вызывает TestField(CbFieldType.IntegerPositive, field, (ulong)(((expectedMask & EIntType.UInt64) != 0) ? expectedValue : defaultValue), (ulong)(defaultValue), ((expectedMask & EIntType.UInt64) != 0) ? CbFieldError.None : CbFieldError.RangeError, CbFieldAccessors.FromStruct<ulong>(x => x.IsInteger(), (x, y) => x.AsUInt64(y)))
```

<a id="sym-16288"></a>

## CbFieldIntegerTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 653 · method

```
CbFieldIntegerTest()
```

AST · строки 653–691

```
656 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos7, 0x00)
657 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos7, 0x7f)
658 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos8, 0x80)
659 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos8, 0xff)
660 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos15, 0x0100)
661 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos15, 0x7fff)
662 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos16, 0x8000)
663 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos16, 0xffff)
664 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos31, 0x0001_0000)
665 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos31, 0x7fff_ffff)
666 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos32, 0x8000_0000)
667 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos32, 0xffff_ffff)
668 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos63, 0x0000_0001_0000_0000)
669 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos63, 0x7fff_ffff_ffff_ffff)
670 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos64, 0x8000_0000_0000_0000)
671 Вызывает TestIntegerField(CbFieldType.IntegerPositive, EIntType.Pos64, 0xffff_ffff_ffff_ffff)
674 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg7, 0x01)
675 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg7, 0x80)
676 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg15, 0x81)
677 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg15, 0x8000)
678 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg31, 0x8001)
679 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg31, 0x8000_0000)
680 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg63, 0x8000_0001)
681 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.Neg63, 0x8000_0000_0000_0000)
682 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.None, 0x8000_0000_0000_0001)
683 Вызывает TestIntegerField(CbFieldType.IntegerNegative, EIntType.None, 0xffff_ffff_ffff_ffff)
687 Объявляет — CbField field = new();
688 Вызывает TestFieldError(CbFieldType.IntegerPositive, field, CbFieldError.TypeError, (ulong)(8))
689 Вызывает TestFieldError(CbFieldType.IntegerNegative, field, CbFieldError.TypeError, (long)(8))
```

<a id="sym-16289"></a>

## CbFieldFloatTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 694 · method

```
CbFieldFloatTest()
```

AST · строки 694–801

```
698 Объявляет — byte[] payload = [0xc0, 0x12, 0x34, 0x56];
699 Вызывает TestField(CbFieldType.Float32, payload, -2.28444433f)
701 Объявляет — CbField field = new(payload, CbFieldType.Float32);
702 Вызывает TestField(CbFieldType.Float64, field, (double)-2.28444433f)
707 Объявляет — byte[] payload = [0xc1, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef];
708 Вызывает TestField(CbFieldType.Float64, payload, -631475.76888888876)
710 Объявляет — CbField field = new(payload, CbFieldType.Float64);
711 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
716 Объявляет — byte[] payload = new byte[9];
717 Вызывает VarInt.WriteUnsigned(payload, ((ulong)(1) << 24) - 1)
718 Объявляет — CbField field = new(payload, CbFieldType.IntegerPositive);
719 Вызывает TestField(CbFieldType.Float32, field, 16_777_215.0f)
720 Вызывает TestField(CbFieldType.Float64, field, 16_777_215.0)
725 Объявляет — byte[] payload = new byte[9];
726 Вызывает VarInt.WriteUnsigned(payload, (ulong)(1) << 24)
727 Объявляет — CbField field = new(payload, CbFieldType.IntegerPositive);
728 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
729 Вызывает TestField(CbFieldType.Float64, field, 16_777_216.0)
734 Объявляет — byte[] payload = new byte[9];
735 Вызывает VarInt.WriteUnsigned(payload, ((ulong)(1) << 53) - 1)
736 Объявляет — CbField field = new(payload, CbFieldType.IntegerPositive);
737 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
738 Вызывает TestField(CbFieldType.Float64, field, 9_007_199_254_740_991.0)
743 Объявляет — byte[] payload = new byte[9];
744 Вызывает VarInt.WriteUnsigned(payload, (ulong)(1) << 53)
745 Объявляет — CbField field = new(payload, CbFieldType.IntegerPositive);
746 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
747 Вызывает TestFieldError(CbFieldType.Float64, field, CbFieldError.RangeError, 8.0)
752 Объявляет — byte[] payload = new byte[9];
753 Вызывает VarInt.WriteUnsigned(payload, ~(ulong)0)
754 Объявляет — CbField field = new(payload, CbFieldType.IntegerPositive);
755 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
756 Вызывает TestFieldError(CbFieldType.Float64, field, CbFieldError.RangeError, 8.0)
761 Объявляет — byte[] payload = new byte[9];
762 Вызывает VarInt.WriteUnsigned(payload, ((ulong)(1) << 24) - 2)
763 Объявляет — CbField field = new(payload, CbFieldType.IntegerNegative);
764 Вызывает TestField(CbFieldType.Float32, field, -16_777_215.0f)
765 Вызывает TestField(CbFieldType.Float64, field, -16_777_215.0)
770 Объявляет — byte[] payload = new byte[9];
771 Вызывает VarInt.WriteUnsigned(payload, ((ulong)(1) << 24) - 1)
772 Объявляет — CbField field = new(payload, CbFieldType.IntegerNegative);
773 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
774 Вызывает TestField(CbFieldType.Float64, field, -16_777_216.0)
779 Объявляет — byte[] payload = new byte[9];
780 Вызывает VarInt.WriteUnsigned(payload, ((ulong)(1) << 53) - 2)
781 Объявляет — CbField field = new(payload, CbFieldType.IntegerNegative);
782 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
783 Вызывает TestField(CbFieldType.Float64, field, -9_007_199_254_740_991.0)
788 Объявляет — byte[] payload = new byte[9];
789 Вызывает VarInt.WriteUnsigned(payload, ((ulong)(1) << 53) - 1)
790 Объявляет — CbField field = new(payload, CbFieldType.IntegerNegative);
791 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.RangeError, 8.0f)
792 Вызывает TestFieldError(CbFieldType.Float64, field, CbFieldError.RangeError, 8.0)
797 Объявляет — CbField field = new();
798 Вызывает TestFieldError(CbFieldType.Float32, field, CbFieldError.TypeError, 8.0f)
799 Вызывает TestFieldError(CbFieldType.Float64, field, CbFieldError.TypeError, 8.0)
```

<a id="sym-16290"></a>

## CbFieldBoolTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 804 · method

```
CbFieldBoolTest()
```

AST · строки 804–818

```
807 Вызывает TestField(CbFieldType.BoolFalse, Array.Empty<byte>(), false, true)
810 Вызывает TestField(CbFieldType.BoolTrue, Array.Empty<byte>(), true, false)
814 Объявляет — CbField defaultField = new();
815 Вызывает TestFieldError(CbFieldType.BoolFalse, defaultField, CbFieldError.TypeError, false)
816 Вызывает TestFieldError(CbFieldType.BoolTrue, defaultField, CbFieldError.TypeError, true)
```

<a id="sym-16291"></a>

## CbFieldObjectAttachmentTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 821 · method

```
CbFieldObjectAttachmentTest()
```

AST · строки 821–843

```
823 Объявляет — byte[] zeroBytes = new byte[20];
824 Объявляет — byte[] sequentialBytes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20];
827 Вызывает TestField(CbFieldType.ObjectAttachment, zeroBytes)
830 Вызывает TestField(CbFieldType.ObjectAttachment, sequentialBytes, (CbObjectAttachment)new IoHash(sequentialBytes))
834 Объявляет — CbField field = new(sequentialBytes, CbFieldType.ObjectAttachment);
835 Вызывает TestField(CbFieldType.ObjectAttachment, field, (CbObjectAttachment)new IoHash(sequentialBytes), (CbObjectAttachment)new IoHash(), CbFieldError.None)
840 Объявляет — CbField defaultField = new();
841 Вызывает TestFieldError(CbFieldType.ObjectAttachment, defaultField, CbFieldError.TypeError, (CbObjectAttachment)new IoHash(sequentialBytes))
```

<a id="sym-16292"></a>

## CbFieldBinaryAttachmentTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 846 · method

```
CbFieldBinaryAttachmentTest()
```

AST · строки 846–868

```
848 Объявляет — byte[] zeroBytes = new byte[20];
849 Объявляет — byte[] sequentialBytes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20];
852 Вызывает TestField(CbFieldType.BinaryAttachment, zeroBytes)
855 Вызывает TestField(CbFieldType.BinaryAttachment, sequentialBytes, (CbBinaryAttachment)new IoHash(sequentialBytes))
859 Объявляет — CbField field = new(sequentialBytes, CbFieldType.BinaryAttachment);
860 Вызывает TestField(CbFieldType.BinaryAttachment, field, (CbBinaryAttachment)new IoHash(sequentialBytes), (CbBinaryAttachment)new IoHash(), CbFieldError.None)
865 Объявляет — CbField defaultField = new();
866 Вызывает TestFieldError(CbFieldType.BinaryAttachment, defaultField, CbFieldError.TypeError, (CbBinaryAttachment)new IoHash(sequentialBytes))
```

<a id="sym-16293"></a>

## CbFieldHashTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 871 · method

```
CbFieldHashTest()
```

AST · строки 871–899

```
873 Объявляет — byte[] zeroBytes = new byte[20];
874 Объявляет — byte[] sequentialBytes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20];
877 Вызывает TestField(CbFieldType.Hash, zeroBytes)
880 Вызывает TestField(CbFieldType.Hash, sequentialBytes, new IoHash(sequentialBytes))
884 Объявляет — CbField defaultField = new();
885 Вызывает TestFieldError(CbFieldType.Hash, defaultField, CbFieldError.TypeError, new IoHash(sequentialBytes))
890 Объявляет — CbField field = new(sequentialBytes, CbFieldType.ObjectAttachment);
891 Вызывает TestField(CbFieldType.Hash, field, new IoHash(sequentialBytes))
896 Объявляет — CbField field = new(sequentialBytes, CbFieldType.BinaryAttachment);
897 Вызывает TestField(CbFieldType.Hash, field, new IoHash(sequentialBytes))
```

<a id="sym-16294"></a>

## CbFieldUuidTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 902 · method

```
CbFieldUuidTest()
```

AST · строки 902–919

```
904 Объявляет — byte[] zeroBytes = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
905 Объявляет — byte[] sequentialBytes = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
906 Объявляет — Guid sequentialGuid = Guid.Parse("00010203-0405-0607-0809-0a0b0c0d0e0f");
909 Вызывает TestField(CbFieldType.Uuid, zeroBytes, new Guid(), sequentialGuid)
912 Вызывает TestField(CbFieldType.Uuid, sequentialBytes, sequentialGuid, new Guid())
916 Объявляет — CbField defaultField = new();
917 Вызывает TestFieldError(CbFieldType.Uuid, defaultField, CbFieldError.TypeError, Guid.NewGuid())
```

<a id="sym-16295"></a>

## CbFieldDateTimeTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 922 · method

```
CbFieldDateTimeTest()
```

AST · строки 922–944

```
925 Вызывает TestField(CbFieldType.DateTime, [0, 0, 0, 0, 0, 0, 0, 0])
928 Вызывает TestField(CbFieldType.DateTime, [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80], new DateTime(0x1020_3040_5060_7080L, DateTimeKind.Utc))
932 Объявляет — byte[] payload = [0, 0, 0, 0, 0, 0, 0, 0];
933 Объявляет — CbField field = new(payload, CbFieldType.DateTime);
934 Вызывает Assert.AreEqual(field.AsDateTime(), new DateTime(0))
939 Объявляет — CbField defaultField = new();
940 Вызывает TestFieldError(CbFieldType.DateTime, defaultField, CbFieldError.TypeError)
941 Объявляет — DateTime defaultValue = new(0x1020_3040_5060_7080L, DateTimeKind.Utc);
942 Вызывает Assert.AreEqual(defaultField.AsDateTime(defaultValue), defaultValue)
```

<a id="sym-16296"></a>

## CbFieldTimeSpanTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 947 · method

```
CbFieldTimeSpanTest()
```

AST · строки 947–969

```
950 Вызывает TestField(CbFieldType.TimeSpan, [0, 0, 0, 0, 0, 0, 0, 0])
953 Вызывает TestField(CbFieldType.TimeSpan, [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80], new TimeSpan(0x1020_3040_5060_7080L))
957 Объявляет — byte[] payload = [0, 0, 0, 0, 0, 0, 0, 0];
958 Объявляет — CbField field = new(payload, CbFieldType.TimeSpan);
959 Вызывает Assert.AreEqual(field.AsTimeSpan(), new TimeSpan(0))
964 Объявляет — CbField defaultField = new();
965 Вызывает TestFieldError(CbFieldType.TimeSpan, defaultField, CbFieldError.TypeError)
966 Объявляет — TimeSpan defaultValue = new(0x1020_3040_5060_7080L);
967 Вызывает Assert.AreEqual(defaultField.AsTimeSpan(defaultValue), defaultValue)
```

<a id="sym-16297"></a>

## CbFieldObjectIdTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 973 · method

```
CbFieldObjectIdTest()
```

AST с фрагментами · строки 973–996

```
976 Вызывает TestField(CbFieldType.ObjectId, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0})
979 Вызывает TestField(CbFieldType.ObjectId, {0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0}, FCbObjectId(MakeMemoryView<byte>({0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0})))
984 Объявляет — byte[] Payload = new byte[]{0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
985 Объявляет — CbField Field = new CbField(Payload, CbFieldType.ObjectId);
986 Вызывает Assert.AreEqual(Field.AsObjectId(), FCbObjectId())
991 Объявляет — CbField DefaultField;
992 Вызывает TestFieldError(CbFieldType.ObjectId, DefaultField, CbFieldError.TypeError)
993 Фрагмент с неоднозначным синтаксисом — FCbObjectId DefaultValue(MakeMemoryView<byte>({0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0}))
993 Операция — ;
994 Вызывает Assert.AreEqual(DefaultField.AsObjectId(DefaultValue), DefaultValue)
```

<a id="sym-16298"></a>

## CbFieldCustomByIdTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 999 · method

```
CbFieldCustomByIdTest()
```

AST с фрагментами · строки 999–1054

```
1001 Объявляет — struct FCustomByIdAccessor
1003 Фрагмент с неоднозначным синтаксисом — explicit FCustomByIdAccessor(uint64 Id) : AsType([Id](CbField& Field, FMemoryView Default)
1004 Возвращает Field.AsCustom(Id, Default)
1004 Фрагмент с неоднозначным синтаксисом — )
1008 Фрагмент с неоднозначным синтаксисом — bool (CbField.*IsType)() = &CbField.IsCustomById
1008 Операция — ;
1009 Операция — TUniqueFunction<FMemoryView (CbField& Field, FMemoryView Default)> AsType
1010 Операция — ;
1014 Объявляет — byte[] Payload = new byte[]{1, 0};
1015 Вызывает TestField(CbFieldType.CustomById, Payload, FCbCustomById{0})
1016 Вызывает TestField(CbFieldType.CustomById, Payload, FMemoryView(), MakeMemoryView<byte>({1, 2, 3}), CbFieldError.None, FCustomByIdAccessor(0))
1017 Вызывает TestFieldError(CbFieldType.CustomById, Payload, CbFieldError.RangeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByIdAccessor(MAX_uint64))
1022 Объявляет — byte[] Payload = new byte[]{5, 0, 1, 2, 3, 4};
1023 Вызывает TestFieldNoClone(CbFieldType.CustomById, Payload, FCbCustomById{0, Payload.Right(4)})
1024 Вызывает TestFieldNoClone(CbFieldType.CustomById, Payload, Payload.Right(4), FMemoryView(), CbFieldError.None, FCustomByIdAccessor(0))
1025 Вызывает TestFieldError(CbFieldType.CustomById, Payload, CbFieldError.RangeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByIdAccessor(MAX_uint64))
1030 Объявляет — byte[] Payload = new byte[]{9, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff};
1031 Вызывает TestField(CbFieldType.CustomById, Payload, FCbCustomById{MAX_uint64})
1032 Вызывает TestField(CbFieldType.CustomById, Payload, FMemoryView(), MakeMemoryView<byte>({1, 2, 3}), CbFieldError.None, FCustomByIdAccessor(MAX_uint64))
1033 Вызывает TestFieldError(CbFieldType.CustomById, Payload, CbFieldError.RangeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByIdAccessor(0))
1038 Объявляет — byte[] Payload = new byte[]{13, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1, 2, 3, 4};
1039 Вызывает TestFieldNoClone(CbFieldType.CustomById, Payload, FCbCustomById{MAX_uint64, Payload.Right(4)})
1040 Вызывает TestFieldNoClone(CbFieldType.CustomById, Payload, Payload.Right(4), FMemoryView(), CbFieldError.None, FCustomByIdAccessor(MAX_uint64))
1041 Вызывает TestFieldError(CbFieldType.CustomById, Payload, CbFieldError.RangeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByIdAccessor(0))
1046 Объявляет — CbField DefaultField;
1047 Вызывает TestFieldError(CbFieldType.CustomById, DefaultField, CbFieldError.TypeError, FCbCustomById{4, MakeMemoryView<byte>({1, 2, 3})})
1048 Вызывает TestFieldError(CbFieldType.CustomById, DefaultField, CbFieldError.TypeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByIdAccessor(0))
1049 Объявляет — byte[] DefaultValue = new byte[]{1, 2, 3};
1050 Вызывает Assert.AreEqual(DefaultField.AsCustom(0, DefaultValue), DefaultValue)
1053 Возвращает true
```

<a id="sym-16299"></a>

## CbFieldCustomByNameTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 1057 · method

```
CbFieldCustomByNameTest()
```

AST с фрагментами · строки 1057–1094

```
1059 Объявляет — struct FCustomByNameAccessor
1061 Объявляет — explicit FCustomByNameAccessor(FAnsiStringView Name) : AsType([Name = FString(Name)]
1062 Фрагмент с неоднозначным синтаксисом — (CbField& Field, FMemoryView Default)
1062 Возвращает Field.AsCustom(TCHAR_TO_ANSI(*Name), Default)
1062 Фрагмент с неоднозначным синтаксисом — )
1066 Фрагмент с неоднозначным синтаксисом — bool (CbField.*IsType)() = &CbField.IsCustomByName
1066 Операция — ;
1067 Операция — TUniqueFunction<FMemoryView (CbField& Field, FMemoryView Default)> AsType
1068 Операция — ;
1072 Объявляет — byte[] Payload = new byte[]{4, 3, 'A', 'B', 'C'};
1073 Вызывает TestField(CbFieldType.CustomByName, Payload, FCbCustomByName{"ABC"})
1074 Вызывает TestField(CbFieldType.CustomByName, Payload, FMemoryView(), MakeMemoryView<byte>({1, 2, 3}), CbFieldError.None, FCustomByNameAccessor("ABC"))
1075 Вызывает TestFieldError(CbFieldType.CustomByName, Payload, CbFieldError.RangeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByNameAccessor("abc"))
1080 Объявляет — byte[] Payload = new byte[]{8, 3, 'A', 'B', 'C', 1, 2, 3, 4};
1081 Вызывает TestFieldNoClone(CbFieldType.CustomByName, Payload, FCbCustomByName{"ABC", Payload.Right(4)})
1082 Вызывает TestFieldNoClone(CbFieldType.CustomByName, Payload, Payload.Right(4), FMemoryView(), CbFieldError.None, FCustomByNameAccessor("ABC"))
1083 Вызывает TestFieldError(CbFieldType.CustomByName, Payload, CbFieldError.RangeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByNameAccessor("abc"))
1088 Объявляет — CbField DefaultField;
1089 Вызывает TestFieldError(CbFieldType.CustomByName, DefaultField, CbFieldError.TypeError, FCbCustomByName{"ABC", MakeMemoryView<byte>({1, 2, 3})})
1090 Вызывает TestFieldError(CbFieldType.CustomByName, DefaultField, CbFieldError.TypeError, MakeMemoryView<byte>({1, 2, 3}), FCustomByNameAccessor("ABC"))
1091 Объявляет — byte[] DefaultValue = new byte[]{1, 2, 3};
1092 Вызывает Assert.AreEqual(DefaultField.AsCustom("ABC", DefaultValue), DefaultValue)
```

<a id="sym-16300"></a>

## CbFieldIterateAttachmentsTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 1097 · method

```
CbFieldIterateAttachmentsTest()
```

AST с фрагментами · строки 1097–1271

```
1099 Объявляет — Func<uint, IoHash> MakeTestHash = (uint Index) => { byte[] Data = new byte[4]; BinaryPrimitives.WriteUInt32LittleEndian(Data, Index); return IoHash.Compute(Data); };
1106 Объявляет — CbFieldIterator Fields;
1108 Объявляет — CbWriter Writer = new CbWriter();
1110 Вызывает Writer.SetName("IgnoredTypeInRoot").AddHash(MakeTestHash(100))
1111 Вызывает Writer.AddObjectAttachment(MakeTestHash(0))
1112 Вызывает Writer.AddBinaryAttachment(MakeTestHash(1))
1113 Вызывает Writer.SetName("ObjAttachmentInRoot").AddObjectAttachment(MakeTestHash(2))
1114 Вызывает Writer.SetName("BinAttachmentInRoot").AddBinaryAttachment(MakeTestHash(3))
1117 Вызывает Writer.BeginArray()
1119 Операция — Writer << 1
1120 Операция — Writer << 2
1122 Вызывает Writer.EndArray()
1124 Вызывает Writer.BeginArray()
1126 Вызывает Writer.AddBinaryAttachment(MakeTestHash(4))
1127 Вызывает Writer.AddBinaryAttachment(MakeTestHash(5))
1129 Вызывает Writer.EndArray()
1131 Вызывает Writer.BeginArray()
1133 Вызывает Writer.BeginArray()
1134 Вызывает Writer.AddBinaryAttachment(MakeTestHash(6))
1135 Вызывает Writer.AddBinaryAttachment(MakeTestHash(7))
1136 Вызывает Writer.EndArray()
1137 Вызывает Writer.BeginArray()
1138 Вызывает Writer.AddBinaryAttachment(MakeTestHash(8))
1139 Вызывает Writer.AddBinaryAttachment(MakeTestHash(9))
1140 Вызывает Writer.EndArray()
1142 Вызывает Writer.EndArray()
1144 Вызывает Writer.BeginArray()
1146 Вызывает Writer.BeginArray()
1147 Операция — Writer << 0
1148 Операция — Writer << false
1149 Вызывает Writer.EndArray()
1150 Вызывает Writer.BeginArray()
1151 Вызывает Writer.AddObjectAttachment(MakeTestHash(10))
1152 Операция — Writer << false
1153 Вызывает Writer.EndArray()
1155 Вызывает Writer.EndArray()
1157 Вызывает Writer.BeginArray()
1159 Вызывает Writer.BeginObject()
1160 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj1").AddObjectAttachment(MakeTestHash(11))
1161 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj2").AddObjectAttachment(MakeTestHash(12))
1162 Вызывает Writer.EndObject()
1163 Вызывает Writer.BeginObject()
1164 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj3").AddObjectAttachment(MakeTestHash(13))
1165 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj4").AddObjectAttachment(MakeTestHash(14))
1166 Вызывает Writer.EndObject()
1168 Вызывает Writer.EndArray()
1170 Вызывает Writer.BeginArray()
1172 Вызывает Writer.BeginObject()
1173 Операция — Writer << "Int" << 0
1174 Операция — Writer << "Bool" << false
1175 Вызывает Writer.EndObject()
1176 Вызывает Writer.BeginObject()
1177 Вызывает Writer.SetName("ObjAttachmentInNonUniObjInUniObj").AddObjectAttachment(MakeTestHash(15))
1178 Операция — Writer << "Bool" << false
1179 Вызывает Writer.EndObject()
1181 Вызывает Writer.EndArray()
1184 Вызывает Writer.BeginObject()
1186 Операция — Writer << "Int1" << 1
1187 Операция — Writer << "Int2" << 2
1189 Вызывает Writer.EndObject()
1191 Вызывает Writer.BeginObject()
1193 Вызывает Writer.SetName("BinAttachmentInUniObj1").AddBinaryAttachment(MakeTestHash(16))
1194 Вызывает Writer.SetName("BinAttachmentInUniObj2").AddBinaryAttachment(MakeTestHash(17))
1196 Вызывает Writer.EndObject()
1198 Вызывает Writer.BeginObject()
1200 Вызывает Writer.SetName("Array1")
1201 Вызывает Writer.BeginArray()
1202 Вызывает Writer.AddBinaryAttachment(MakeTestHash(18))
1203 Вызывает Writer.AddBinaryAttachment(MakeTestHash(19))
1204 Вызывает Writer.EndArray()
1205 Вызывает Writer.SetName("Array2")
1206 Вызывает Writer.BeginArray()
1207 Вызывает Writer.AddBinaryAttachment(MakeTestHash(20))
1208 Вызывает Writer.AddBinaryAttachment(MakeTestHash(21))
1209 Вызывает Writer.EndArray()
1211 Вызывает Writer.EndObject()
1213 Вызывает Writer.BeginObject()
1215 Вызывает Writer.SetName("Array1")
1216 Вызывает Writer.BeginArray()
1217 Операция — Writer << 0
1218 Операция — Writer << false
1219 Вызывает Writer.EndArray()
1220 Вызывает Writer.SetName("Array2")
1221 Вызывает Writer.BeginArray()
1222 Вызывает Writer.AddObjectAttachment(MakeTestHash(22))
1223 Операция — Writer << false
1224 Вызывает Writer.EndArray()
1226 Вызывает Writer.EndObject()
1228 Вызывает Writer.BeginObject()
1230 Вызывает Writer.SetName("Object1")
1231 Вызывает Writer.BeginObject()
1232 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj1").AddObjectAttachment(MakeTestHash(23))
1233 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj2").AddObjectAttachment(MakeTestHash(24))
1234 Вызывает Writer.EndObject()
1235 Вызывает Writer.SetName("Object2")
1236 Вызывает Writer.BeginObject()
1237 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj3").AddObjectAttachment(MakeTestHash(25))
1238 Вызывает Writer.SetName("ObjAttachmentInUniObjInUniObj4").AddObjectAttachment(MakeTestHash(26))
1239 Вызывает Writer.EndObject()
1241 Вызывает Writer.EndObject()
1243 Вызывает Writer.BeginObject()
1245 Вызывает Writer.SetName("Object1")
1246 Вызывает Writer.BeginObject()
1247 Операция — Writer << "Int" << 0
1248 Операция — Writer << "Bool" << false
1249 Вызывает Writer.EndObject()
1250 Вызывает Writer.SetName("Object2")
1251 Вызывает Writer.BeginObject()
1252 Вызывает Writer.SetName("ObjAttachmentInNonUniObjInUniObj").AddObjectAttachment(MakeTestHash(27))
1253 Операция — Writer << "Bool" << false
1254 Вызывает Writer.EndObject()
1256 Вызывает Writer.EndObject()
1258 Записывает в Fields значение Writer.Save()
1261 Вызывает Assert.AreEqual(ValidateCompactBinaryRange(Fields.GetOuterBuffer(), ECbValidateMode.All), ECbValidateError.None)
1263 Объявляет — uint AttachmentIndex = 0;
1264 Вызывает Fields.IterateRangeAttachments([this, &AttachmentIndex, &MakeTestHash](CbField Field) { Assert.IsTrue(FString.Printf(AttachmentIndex), Field.IsAttachment())
1267 Вызывает Assert.AreEqual(FString.Printf(AttachmentIndex), Field.AsAttachment(), MakeTestHash(AttachmentIndex))
1268 Операция — ++AttachmentIndex
```

<a id="sym-16301"></a>

## CbFieldBufferTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 1274 · method

```
CbFieldBufferTest()
```

AST с фрагментами · строки 1274–1399

```
1276 Вызывает static_assert(std.is_constructible<CbField>.value, "Missing constructor for CbField")
1277 Вызывает static_assert(std.is_constructible<CbField, CbField&>.value, "Missing constructor for CbField")
1278 Вызывает static_assert(std.is_constructible<CbField, CbField&&>.value, "Missing constructor for CbField")
1280 Вызывает static_assert(std.is_constructible<CbField, FSharedBuffer&>.value, "Missing constructor for CbField")
1281 Вызывает static_assert(std.is_constructible<CbField, FSharedBuffer&&>.value, "Missing constructor for CbField")
1283 Вызывает static_assert(std.is_constructible<CbField, CbField&, FSharedBuffer&>.value, "Missing constructor for CbField")
1284 Вызывает static_assert(std.is_constructible<CbField, CbField&, CbFieldIterator&>.value, "Missing constructor for CbField")
1285 Вызывает static_assert(std.is_constructible<CbField, CbField&, CbField&>.value, "Missing constructor for CbField")
1286 Вызывает static_assert(std.is_constructible<CbField, CbField&, CbArray&>.value, "Missing constructor for CbField")
1287 Вызывает static_assert(std.is_constructible<CbField, CbField&, FCbObject&>.value, "Missing constructor for CbField")
1289 Вызывает static_assert(std.is_constructible<CbField, CbField&, FSharedBuffer&&>.value, "Missing constructor for CbField")
1290 Вызывает static_assert(std.is_constructible<CbField, CbField&, CbFieldIterator&&>.value, "Missing constructor for CbField")
1291 Вызывает static_assert(std.is_constructible<CbField, CbField&, CbField&&>.value, "Missing constructor for CbField")
1292 Вызывает static_assert(std.is_constructible<CbField, CbField&, CbArray&&>.value, "Missing constructor for CbField")
1293 Вызывает static_assert(std.is_constructible<CbField, CbField&, FCbObject&&>.value, "Missing constructor for CbField")
1297 Объявляет — CbField DefaultField;
1298 Вызывает Assert.IsFalse(DefaultField.HasValue())
1299 Вызывает Assert.IsFalse(DefaultField.IsOwned())
1300 Вызывает DefaultField.MakeOwned()
1301 Вызывает Assert.IsTrue(DefaultField.IsOwned())
1306 Объявляет — byte[] Payload = new byte[]{ (byte)(CbFieldType.Binary), 3, 4, 5, 6 };
1307 Объявляет — FSharedBuffer ViewBuffer = FSharedBuffer.MakeView(Payload);
1308 Объявляет — FSharedBuffer OwnedBuffer = FSharedBuffer.Clone(ViewBuffer);
1310 Вложенное определение — CbField View(ViewBuffer);
1311 Объявляет — CbField ViewMove
1311 Операция — {FSharedBuffer(ViewBuffer)}
1312 Вложенное определение — CbField ViewOuterField(ImplicitConv<CbField>(View), ViewBuffer);
1313 Вложенное определение — CbField ViewOuterBuffer(ImplicitConv<CbField>(View), View);
1314 Вложенное определение — CbField Owned(OwnedBuffer);
1315 Объявляет — CbField OwnedMove
1315 Операция — {FSharedBuffer(OwnedBuffer)}
1316 Вложенное определение — CbField OwnedOuterField(ImplicitConv<CbField>(Owned), OwnedBuffer);
1317 Вложенное определение — CbField OwnedOuterBuffer(ImplicitConv<CbField>(Owned), Owned);
1323 Вызывает Assert.AreEqual(View.AsBinaryView(), ViewBuffer.GetView().Right(3))
1324 Вызывает Assert.AreEqual(ViewMove.AsBinaryView(), View.AsBinaryView())
1325 Вызывает Assert.AreEqual(ViewOuterField.AsBinaryView(), View.AsBinaryView())
1326 Вызывает Assert.AreEqual(ViewOuterBuffer.AsBinaryView(), View.AsBinaryView())
1327 Вызывает Assert.AreEqual(Owned.AsBinaryView(), OwnedBuffer.GetView().Right(3))
1328 Вызывает Assert.AreEqual(OwnedMove.AsBinaryView(), Owned.AsBinaryView())
1329 Вызывает Assert.AreEqual(OwnedOuterField.AsBinaryView(), Owned.AsBinaryView())
1330 Вызывает Assert.AreEqual(OwnedOuterBuffer.AsBinaryView(), Owned.AsBinaryView())
1332 Вызывает Assert.IsFalse(View.IsOwned())
1333 Вызывает Assert.IsFalse(ViewMove.IsOwned())
1334 Вызывает Assert.IsFalse(ViewOuterField.IsOwned())
1335 Вызывает Assert.IsFalse(ViewOuterBuffer.IsOwned())
1336 Вызывает Assert.IsTrue(Owned.IsOwned())
1337 Вызывает Assert.IsTrue(OwnedMove.IsOwned())
1338 Вызывает Assert.IsTrue(OwnedOuterField.IsOwned())
1339 Вызывает Assert.IsTrue(OwnedOuterBuffer.IsOwned())
1341 Вызывает View.MakeOwned()
1342 Вызывает Owned.MakeOwned()
1343 Вызывает Assert.AreNotEqual(View.AsBinaryView(), ViewBuffer.GetView().Right(3))
1344 Вызывает Assert.IsTrue(View.IsOwned())
1345 Вызывает Assert.AreEqual(Owned.AsBinaryView(), OwnedBuffer.GetView().Right(3))
1346 Вызывает Assert.IsTrue(Owned.IsOwned())
1351 Объявляет — byte[] Payload = new byte[]{ (byte)(CbFieldType.Binary), 3, 4, 5, 6 };
1352 Объявляет — CbField Field = new CbField(Payload);
1354 Объявляет — CbField VoidView = CbField.MakeView(Payload);
1355 Объявляет — CbField VoidClone = CbField.Clone(Payload);
1356 Объявляет — CbField FieldView = CbField.MakeView(Field);
1357 Объявляет — CbField FieldClone = CbField.Clone(Field);
1358 Объявляет — CbField FieldViewClone = CbField.Clone(FieldView);
1360 Вызывает Assert.AreEqual(VoidView.AsBinaryView(), Payload.Right(3))
1361 Вызывает Assert.AreNotEqual(VoidClone.AsBinaryView(), Payload.Right(3))
1362 Вызывает Assert.IsTrue(VoidClone.AsBinaryView().Span.SequenceEqual(VoidView.AsBinaryView()))
1363 Вызывает Assert.AreEqual(FieldView.AsBinaryView(), Payload.Right(3))
1364 Вызывает Assert.AreNotEqual(FieldClone.AsBinaryView(), Payload.Right(3))
1365 Вызывает Assert.IsTrue(FieldClone.AsBinaryView().Span.SequenceEqual(VoidView.AsBinaryView()))
1366 Вызывает Assert.AreNotEqual(FieldViewClone.AsBinaryView(), FieldView.AsBinaryView())
1367 Вызывает Assert.IsTrue(FieldViewClone.AsBinaryView().Span.SequenceEqual(VoidView.AsBinaryView()))
1369 Вызывает Assert.IsFalse(VoidView.IsOwned())
1370 Вызывает Assert.IsTrue(VoidClone.IsOwned())
1371 Вызывает Assert.IsFalse(FieldView.IsOwned())
1372 Вызывает Assert.IsTrue(FieldClone.IsOwned())
1373 Вызывает Assert.IsTrue(FieldViewClone.IsOwned())
1378 Объявляет — byte[] Payload = new byte[]{ 3, 4, 5, 6 };
1379 Объявляет — CbField Field = new CbField(Payload, CbFieldType.Binary);
1381 Объявляет — CbField FieldView = CbField.MakeView(Field);
1382 Объявляет — CbField FieldClone = CbField.Clone(Field);
1383 Объявляет — CbField FieldViewClone = CbField.Clone(FieldView);
1385 Вызывает Assert.AreEqual(FieldView.AsBinaryView(), Payload.Right(3))
1386 Вызывает Assert.IsTrue(FieldClone.AsBinaryView().Span.SequenceEqual(FieldView.AsBinaryView()))
1387 Вызывает Assert.IsTrue(FieldViewClone.AsBinaryView().Span.SequenceEqual(FieldView.AsBinaryView()))
1389 Вызывает Assert.IsFalse(FieldView.IsOwned())
1390 Вызывает Assert.IsTrue(FieldClone.IsOwned())
1391 Вызывает Assert.IsTrue(FieldViewClone.IsOwned())
1393 Вызывает FieldView.MakeOwned()
1394 Вызывает Assert.IsTrue(FieldView.AsBinaryView().Span.SequenceEqual(Payload.Right(3)))
1395 Вызывает Assert.IsTrue(FieldView.IsOwned())
1398 Возвращает true
```

<a id="sym-16302"></a>

## CbArrayBufferTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 1402 · method

```
CbArrayBufferTest()
```

AST с фрагментами · строки 1402–1427

```
1404 Вызывает static_assert(std.is_constructible<CbArray>.value, "Missing constructor for CbArray")
1405 Вызывает static_assert(std.is_constructible<CbArray, CbArray&>.value, "Missing constructor for CbArray")
1406 Вызывает static_assert(std.is_constructible<CbArray, CbArray&&>.value, "Missing constructor for CbArray")
1408 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, FSharedBuffer&>.value, "Missing constructor for CbArray")
1409 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, CbFieldIterator&>.value, "Missing constructor for CbArray")
1410 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, CbField&>.value, "Missing constructor for CbArray")
1411 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, CbArray&>.value, "Missing constructor for CbArray")
1412 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, FCbObject&>.value, "Missing constructor for CbArray")
1414 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, FSharedBuffer&&>.value, "Missing constructor for CbArray")
1415 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, CbFieldIterator&&>.value, "Missing constructor for CbArray")
1416 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, CbField&&>.value, "Missing constructor for CbArray")
1417 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, CbArray&&>.value, "Missing constructor for CbArray")
1418 Вызывает static_assert(std.is_constructible<CbArray, CbArray&, FCbObject&&>.value, "Missing constructor for CbArray")
1422 Объявляет — CbArray DefaultArray;
1423 Вызывает Assert.IsFalse(DefaultArray.IsOwned())
1424 Вызывает DefaultArray.MakeOwned()
1425 Вызывает Assert.IsTrue(DefaultArray.IsOwned())
```

<a id="sym-16303"></a>

## CbObjectBufferTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 1430 · method

```
CbObjectBufferTest()
```

AST с фрагментами · строки 1430–1457

```
1432 Вызывает static_assert(std.is_constructible<FCbObject>.value, "Missing constructor for FCbObject")
1433 Вызывает static_assert(std.is_constructible<FCbObject, FCbObject&&>.value, "Missing constructor for FCbObject")
1434 Вызывает static_assert(std.is_constructible<FCbObject, FCbObject&&>.value, "Missing constructor for FCbObject")
1436 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, FSharedBuffer&>.value, "Missing constructor for FCbObject")
1437 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, CbFieldIterator&>.value, "Missing constructor for FCbObject")
1438 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, CbField&>.value, "Missing constructor for FCbObject")
1439 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, CbArray&>.value, "Missing constructor for FCbObject")
1440 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, FCbObject&>.value, "Missing constructor for FCbObject")
1442 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, FSharedBuffer&&>.value, "Missing constructor for FCbObject")
1443 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, CbFieldIterator&&>.value, "Missing constructor for FCbObject")
1444 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, CbField&&>.value, "Missing constructor for FCbObject")
1445 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, CbArray&&>.value, "Missing constructor for FCbObject")
1446 Вызывает static_assert(std.is_constructible<FCbObject, FCbObjectView&, FCbObject&&>.value, "Missing constructor for FCbObject")
1450 Объявляет — FCbObject DefaultObject;
1451 Вызывает Assert.IsFalse(DefaultObject.IsOwned())
1452 Вызывает DefaultObject.MakeOwned()
1453 Вызывает Assert.IsTrue(DefaultObject.IsOwned())
1456 Возвращает true
```

<a id="sym-16304"></a>

## CbFieldBufferIterator

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 1460 · method

```
CbFieldBufferIterator()
```

AST с фрагментами · строки 1460–1601

```
1462 Вызывает static_assert(std.is_constructible<CbFieldIterator, CbFieldIterator&>.value, "Missing constructor for CbFieldIterator")
1463 Вызывает static_assert(std.is_constructible<CbFieldIterator, CbFieldIterator&&>.value, "Missing constructor for CbFieldIterator")
1465 Вызывает static_assert(std.is_constructible<CbFieldIterator, CbFieldIterator&>.value, "Missing constructor for CbFieldIterator")
1466 Вызывает static_assert(std.is_constructible<CbFieldIterator, CbFieldIterator&&>.value, "Missing constructor for CbFieldIterator")
1468 Объявляет — auto GetCount = [](auto It) -> uint
1470 Объявляет — uint Count = 0;
1471 Цикл — for (; It; ++It)
1473   Операция — ++Count
1475 Возвращает Count
1476 Операция — ;
1480 Вызывает Assert.AreEqual(GetCount(CbFieldIterator()), 0)
1481 Вызывает Assert.AreEqual(GetCount(CbFieldIterator()), 0)
1486 Объявляет — byte T = (byte)(CbFieldType.IntegerPositive);
1487 Объявляет — byte[] Payload = new byte[]{ T, 0, T, 1, T, 2, T, 3 };
1489 Объявляет — FSharedBuffer View = FSharedBuffer.MakeView(Payload);
1490 Объявляет — FSharedBuffer Clone = FSharedBuffer.Clone(View);
1492 Объявляет — FMemoryView EmptyView;
1493 Объявляет — FSharedBuffer NullBuffer;
1495 Объявляет — CbFieldIterator FieldViewIt = CbFieldIterator.MakeRange(View);
1496 Объявляет — CbFieldIterator FieldIt = CbFieldIterator.MakeRange(View);
1498 Вызывает Assert.AreEqual(FieldViewIt.GetRangeHash(), FBlake3.HashBuffer(View))
1499 Вызывает Assert.AreEqual(FieldIt.GetRangeHash(), FBlake3.HashBuffer(View))
1501 Объявляет — FMemoryView RangeView;
1502 Вызывает Assert.IsTrue(FieldViewIt.TryGetRangeView(RangeView) && RangeView == Payload)
1503 Вызывает Assert.IsTrue(FieldIt.TryGetRangeView(RangeView) && RangeView == Payload)
1505 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.CloneRange(CbFieldIterator())), 0)
1506 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.CloneRange(CbFieldIterator())), 0)
1507 Объявляет — CbFieldIterator FieldViewItClone = CbFieldIterator.CloneRange(FieldViewIt);
1508 Объявляет — CbFieldIterator FieldItClone = CbFieldIterator.CloneRange(FieldIt);
1509 Вызывает Assert.AreEqual(GetCount(FieldViewItClone), 4)
1510 Вызывает Assert.AreEqual(GetCount(FieldItClone), 4)
1511 Вызывает Assert.AreNotEqual(FieldViewItClone, FieldIt)
1512 Вызывает Assert.AreNotEqual(FieldItClone, FieldIt)
1514 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRange(EmptyView)), 0)
1515 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRange(NullBuffer)), 0)
1516 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRange(FSharedBuffer(NullBuffer))), 0)
1518 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRange(Payload)), 4)
1519 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRange(Clone)), 4)
1520 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRange(FSharedBuffer(Clone))), 4)
1522 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRangeView(CbFieldIterator.MakeRange(View), NullBuffer)), 4)
1523 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRangeView(CbFieldIterator.MakeRange(View), FSharedBuffer(NullBuffer))), 4)
1524 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRangeView(CbFieldIterator.MakeRange(View), View)), 4)
1525 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRangeView(CbFieldIterator.MakeRange(View), FSharedBuffer(View))), 4)
1526 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRangeView(CbFieldIterator.MakeRange(Clone), Clone)), 4)
1527 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeRangeView(CbFieldIterator.MakeRange(Clone), FSharedBuffer(Clone))), 4)
1529 Вызывает Assert.AreEqual(GetCount(CbFieldIterator(FieldIt)), 4)
1530 Вызывает Assert.AreEqual(GetCount(CbFieldIterator(CbFieldIterator(FieldIt))), 4)
1533 Объявляет — byte[] UniformPayload = new byte[]{ 0, 1, 2, 3 };
1534 Объявляет — CbFieldIterator UniformFieldViewIt = CbFieldIterator.MakeRange(UniformPayload, CbFieldType.IntegerPositive);
1535 Вызывает Assert.AreEqual(UniformFieldViewIt.GetRangeHash(), FieldViewIt.GetRangeHash())
1536 Вызывает Assert.IsFalse(UniformFieldViewIt.TryGetRangeView(RangeView))
1537 Объявляет — FSharedBuffer UniformView = FSharedBuffer.MakeView(UniformPayload);
1538 Объявляет — CbFieldIterator UniformFieldIt = CbFieldIterator.MakeRange(UniformView, CbFieldType.IntegerPositive);
1539 Вызывает Assert.AreEqual(UniformFieldIt.GetRangeHash(), FieldViewIt.GetRangeHash())
1540 Вызывает Assert.IsFalse(UniformFieldIt.TryGetRangeView(RangeView))
1543 Вызывает Assert.IsTrue(FieldViewIt.Equals(FieldViewIt))
1544 Вызывает Assert.IsTrue(FieldViewIt.Equals(FieldIt))
1545 Вызывает Assert.IsTrue(FieldIt.Equals(FieldIt))
1546 Вызывает Assert.IsTrue(FieldIt.Equals(FieldViewIt))
1547 Вызывает Assert.IsFalse(FieldViewIt.Equals(FieldViewItClone))
1548 Вызывает Assert.IsFalse(FieldIt.Equals(FieldItClone))
1549 Вызывает Assert.IsTrue(UniformFieldViewIt.Equals(UniformFieldViewIt))
1550 Вызывает Assert.IsTrue(UniformFieldViewIt.Equals(UniformFieldIt))
1551 Вызывает Assert.IsTrue(UniformFieldIt.Equals(UniformFieldIt))
1552 Вызывает Assert.IsTrue(UniformFieldIt.Equals(UniformFieldViewIt))
1553 Вызывает Assert.IsFalse(TEXT("CbFieldIterator.Equals(SamePayload, DifferentEnd)"), CbFieldIterator.MakeRange(UniformPayload, CbFieldType.IntegerPositive) .Equals(CbFieldIterator.MakeRange(UniformPayload.LeftChop(1), CbFieldType.IntegerPositive)))
1556 Вызывает Assert.IsFalse(TEXT("CbFieldIterator.Equals(DifferentPayload, SameEnd)"), CbFieldIterator.MakeRange(UniformPayload, CbFieldType.IntegerPositive) .Equals(CbFieldIterator.MakeRange(UniformPayload.RightChop(1), CbFieldType.IntegerPositive)))
1561 Объявляет — byte[] CopyBytes = new byte[Payload.Length];
1562 Вызывает FieldViewIt.CopyRangeTo(CopyBytes)
1563 Вызывает Assert.IsTrue(CopyBytes.Span.SequenceEqual(Payload))
1564 Вызывает FieldIt.CopyRangeTo(CopyBytes)
1565 Вызывает Assert.IsTrue(CopyBytes.Span.SequenceEqual(Payload))
1566 Вызывает UniformFieldViewIt.CopyRangeTo(CopyBytes)
1567 Вызывает Assert.IsTrue(CopyBytes.Span.SequenceEqual(Payload))
1570 Объявляет — CbFieldIterator OwnedFromView = UniformFieldIt;
1571 Вызывает OwnedFromView.MakeRangeOwned()
1572 Вызывает Assert.IsTrue(OwnedFromView.TryGetRangeView(RangeView) && RangeView.Span.SequenceEqual(Payload))
1573 Объявляет — CbFieldIterator OwnedFromOwned = OwnedFromView;
1574 Вызывает OwnedFromOwned.MakeRangeOwned()
1575 Вызывает Assert.AreEqual(OwnedFromOwned, OwnedFromView)
1585 Объявляет — byte T = (byte)(CbFieldType.IntegerPositive);
1586 Объявляет — byte[] Payload = new byte[]{ T, 0 };
1588 Объявляет — FSharedBuffer View = FSharedBuffer.MakeView(Payload);
1589 Объявляет — FSharedBuffer Clone = FSharedBuffer.Clone(View);
1591 Вложенное определение — CbField FieldView(Payload);
1592 Объявляет — CbField Field = new CbField(View);
1594 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeSingle(FieldView)), 1)
1595 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeSingle(CbField(FieldView))), 1)
1596 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeSingle(Field)), 1)
1597 Вызывает Assert.AreEqual(GetCount(CbFieldIterator.MakeSingle(CbField(Field))), 1)
1600 Возвращает true
```

<a id="sym-16305"></a>

## CbFieldParseTest

Source/Programs/Shared/EpicGames.Serialization.Tests/EngineTests.cs, строка 1605 · method

```
CbFieldParseTest()
```

AST · строки 1605–1659

```
1611 Вложенное определение — static void ParseObject(CbObject obj, ref uint a, ref uint b, ref uint c, ref uint d)
1643 Вложенное определение — static bool TestParseObject(byte[] data, uint a, uint b, uint c, uint d)
1650 Объявляет — byte t = (byte)(CbFieldType.IntegerPositive | CbFieldType.HasFieldName);
1651 Вызывает Assert.IsTrue(TestParseObject([0], 0, 0, 0, 0))
1652 Вызывает Assert.IsTrue(TestParseObject([16, t, 1, (byte)'A', 1, t, 1, (byte)'B', 2, t, 1, (byte)'C', 3, t, 1, (byte)'D', 4], 1, 2, 3, 4))
1653 Вызывает Assert.IsTrue(TestParseObject([16, t, 1, (byte)'B', 2, t, 1, (byte)'C', 3, t, 1, (byte)'D', 4, t, 1, (byte)'A', 1], 1, 2, 3, 4))
1654 Вызывает Assert.IsTrue(TestParseObject([12, t, 1, (byte)'B', 2, t, 1, (byte)'C', 3, t, 1, (byte)'D', 4], 0, 2, 3, 4))
1655 Вызывает Assert.IsTrue(TestParseObject([8, t, 1, (byte)'B', 2, t, 1, (byte)'C', 3], 0, 2, 3, 0))
1656 Вызывает Assert.IsTrue(TestParseObject([20, t, 1, (byte)'A', 1, t, 1, (byte)'B', 2, t, 1, (byte)'C', 3, t, 1, (byte)'D', 4, t, 1, (byte)'E', 5], 1, 2, 3, 4))
1657 Вызывает Assert.IsTrue(TestParseObject([20, t, 1, (byte)'E', 5, t, 1, (byte)'A', 1, t, 1, (byte)'B', 2, t, 1, (byte)'C', 3, t, 1, (byte)'D', 4], 1, 2, 3, 4))
1658 Вызывает Assert.IsTrue(TestParseObject([16, t, 1, (byte)'D', 4, t, 1, (byte)'C', 3, t, 1, (byte)'B', 2, t, 1, (byte)'A', 1], 1, 2, 3, 4))
```

<a id="sym-16306"></a>

## OverflowTest

Source/Programs/Shared/EpicGames.Serialization.Tests/JupiterTests.cs, строка 16 · method

```
OverflowTest()
```

AST · строки 16–28

```
18 Объявляет — CbWriter writer = new();
20 Вызывает writer.BeginArray()
21 Цикл — for (int idx = 0; idx < 128; idx++)
23   Вызывает writer.WriteNullValue()
25 Вызывает writer.EndArray()
27 Вызывает writer.ToByteArray()
```

<a id="sym-16307"></a>

## EmbeddedObject

Source/Programs/Shared/EpicGames.Serialization.Tests/JupiterTests.cs, строка 31 · method

```
EmbeddedObject()
```

AST · строки 31–48

```
33 Объявляет — CbWriter writer1 = new();
34 Вызывает writer1.BeginObject()
35 Вызывает writer1.WriteInteger("a", 1)
36 Вызывает writer1.WriteUtf8String("b", new Utf8String("hello"))
37 Вызывает writer1.EndObject()
39 Объявляет — CbObject object1 = writer1.ToObject();
41 Объявляет — CbWriter writer2 = new();
42 Вызывает writer2.BeginObject()
43 Вызывает writer2.WriteObject("ref", object1)
44 Вызывает writer2.EndObject()
46 Объявляет — CbObject object2 = writer2.ToObject();
47 Вызывает Assert.AreEqual(21, object2.GetSize())
```

<a id="sym-16308"></a>

## BuildObject

Source/Programs/Shared/EpicGames.Serialization.Tests/JupiterTests.cs, строка 51 · method

```
BuildObject()
```

AST · строки 51–78

```
53 Объявляет — byte[] bytes = File.ReadAllBytes("CompactBinaryObjects/build");
55 Объявляет — ReadOnlyMemory<byte> memory = new(bytes);
56 Объявляет — CbField o = new(memory);
58 Вызывает Assert.AreEqual(new Utf8String("BuildAction"), o.Name)
59 Объявляет — List<CbField> buildActionFields = [.. o];
60 Вызывает Assert.AreEqual(3, buildActionFields.Count)
61 Вызывает Assert.AreEqual(new Utf8String("Function"), buildActionFields[0].Name)
62 Вызывает Assert.AreEqual(new Utf8String("Constants"), buildActionFields[1].Name)
63 Вызывает Assert.AreEqual(new Utf8String("Inputs"), buildActionFields[2].Name)
65 Объявляет — List<CbField> constantsFields = [.. buildActionFields[1]];
66 Вызывает Assert.AreEqual(3, constantsFields.Count)
67 Вызывает Assert.AreEqual(new Utf8String("TextureBuildSettings"), constantsFields[0].Name)
68 Вызывает Assert.AreEqual(new Utf8String("TextureOutputSettings"), constantsFields[1].Name)
69 Вызывает Assert.AreEqual(new Utf8String("TextureSource"), constantsFields[2].Name)
71 Объявляет — List<CbField> inputsFields = [.. buildActionFields[2]];
72 Вызывает Assert.AreEqual(1, inputsFields.Count)
73 Вызывает Assert.AreEqual(new Utf8String("7587B323422942733DDD048A91709FDE"), inputsFields[0].Name)
74 Вызывает Assert.IsTrue(inputsFields[0].IsBinaryAttachment())
75 Вызывает Assert.IsTrue(inputsFields[0].IsAttachment())
76 Вызывает Assert.IsFalse(inputsFields[0].IsObjectAttachment())
77 Вызывает Assert.AreEqual(IoHash.Parse("f855382171a0b1e5a1c653aa6c5121a05cbf4ba0"), inputsFields[0].AsHash())
```

<a id="sym-16309"></a>

## ReferenceOutput

Source/Programs/Shared/EpicGames.Serialization.Tests/JupiterTests.cs, строка 81 · method

```
ReferenceOutput()
```

AST · строки 81–98

```
83 Объявляет — byte[] bytes = File.ReadAllBytes("CompactBinaryObjects/ReferenceOutput");
85 Объявляет — ReadOnlyMemory<byte> memory = new(bytes);
86 Объявляет — CbField o = new(memory);
88 Вызывает Assert.AreEqual(new Utf8String("BuildOutput"), o.Name)
89 Объявляет — List<CbField> buildActionFields = [.. o];
90 Вызывает Assert.AreEqual(1, buildActionFields.Count)
91 Объявляет — CbField payloads = buildActionFields[0];
92 Объявляет — List<CbField> payloadFields = [.. payloads];
93 Вызывает Assert.AreEqual(3, payloadFields.Count)
95 Вызывает Assert.AreEqual(IoHash.Parse("5d8a6dc277c968f0d027c98f879c955c1905c293"), payloadFields[0]["RawHash"]!.AsHash())
96 Вызывает Assert.AreEqual(IoHash.Parse("313f0d0d334100d83aeb1ee2c42794fd087cb0ae"), payloadFields[1]["RawHash"]!.AsHash())
97 Вызывает Assert.AreEqual(IoHash.Parse("c7a03f83c08cdca882110ecf2b5654ee3b09b11e"), payloadFields[2]["RawHash"]!.AsHash())
```

<a id="sym-16310"></a>

## CompactBinary

Source/Programs/Shared/EpicGames.Serialization.Tests/JupiterTests.cs, строка 101 · method

```
CompactBinary()
```

AST · строки 101–114

```
103 Объявляет — byte[] bytes = File.ReadAllBytes("CompactBinaryObjects/compact_binary");
105 Объявляет — CbObject o = new(bytes);
106 Вызывает Assert.AreEqual(Utf8String.Empty, o.AsField().Name)
107 Объявляет — List<CbField> buildActionFields = [.. o];
108 Вызывает Assert.AreEqual(3, buildActionFields.Count)
109 Объявляет — CbField payloads = buildActionFields[0];
110 Объявляет — List<CbField> payloadFields = [.. payloads];
111 Вызывает Assert.AreEqual(2, payloadFields.Count)
113 Вызывает Assert.AreEqual("{\"Key\":{\"Bucket\":\"EditorDomainPackage\",\"Hash\":\"37dbaa409ef30ba67f18c8fc2faaf606636cb915\"},\"Meta\":{\"FileSize\":24789},\"Attachments\":[{\"Id\":\"000000000000000000000001\",\"RawHash\":\"da6fc57e4b9f91377c9509ea0ad567bacb3796c5\",\"RawSize\":24789}]}", o.ToJson())
```

<a id="sym-16311"></a>

## WriteArray

Source/Programs/Shared/EpicGames.Serialization.Tests/JupiterTests.cs, строка 117 · method

```
WriteArray()
```

AST · строки 117–142

```
119 Объявляет — IoHash hash1 = IoHash.Parse("5d8a6dc277c968f0d027c98f879c955c1905c293");
120 Объявляет — IoHash hash2 = IoHash.Parse("313f0d0d334100d83aeb1ee2c42794fd087cb0ae");
122 Объявляет — CbWriter writer = new();
123 Вызывает writer.BeginObject()
124 Вызывает writer.BeginUniformArray("needs", CbFieldType.Hash)
125 Вызывает writer.WriteHashValue(hash1)
126 Вызывает writer.WriteHashValue(hash2)
127 Вызывает writer.EndUniformArray()
128 Вызывает writer.EndObject()
130 Объявляет — byte[] objectData = writer.ToByteArray();
131 Объявляет — ReadOnlyMemory<byte> memory = new(objectData);
132 Объявляет — CbField o = new(memory);
135 Вызывает Assert.AreEqual(Utf8String.Empty, o.Name)
136 Объявляет — List<CbField> fields = [.. o];
137 Вызывает Assert.AreEqual(1, fields.Count)
138 Объявляет — CbField? needs = o["needs"];
139 Объявляет — List<CbField> blobList = [.. needs!.AsArray()];
140 Объявляет — IoHash[] blobs = [.. blobList.Select(field => field.AsHash())];
141 Вызывает CollectionAssert.AreEqual(new IoHash[] { hash1, hash2 }, blobs)
```

<a id="sym-16312"></a>

## WriteObject

Source/Programs/Shared/EpicGames.Serialization.Tests/JupiterTests.cs, строка 145 · method

```
WriteObject()
```

AST · строки 145–169

```
147 Объявляет — IoHash hash1 = IoHash.Parse("5d8a6dc277c968f0d027c98f879c955c1905c293");
149 Объявляет — CbWriter writer = new();
150 Вызывает writer.BeginObject()
151 Вызывает writer.WriteUtf8String("string", new Utf8String("test"))
152 Вызывает writer.WriteBinaryAttachment("hash", hash1)
153 Вызывает writer.EndObject()
155 Объявляет — byte[] objectData = writer.ToByteArray();
156 Объявляет — ReadOnlyMemory<byte> memory = new(objectData);
157 Объявляет — CbField o = new(memory);
160 Вызывает Assert.AreEqual(Utf8String.Empty, o.Name)
161 Объявляет — List<CbField> fields = [.. o];
162 Вызывает Assert.AreEqual(2, fields.Count)
164 Объявляет — CbField? stringField = o["string"];
165 Вызывает Assert.AreEqual(new Utf8String("test"), stringField!.AsUtf8String())
167 Объявляет — CbField? hashField = o["hash"];
168 Вызывает Assert.AreEqual(hash1, hashField!.AsAttachment())
```

<a id="sym-16313"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 42 · method

```
GetHashCode()
```

AST · строки 42–42

```
42 Результат выражения — HashCode.Combine(A, B, C)
```

<a id="sym-16314"></a>

## RoundTrip

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 46 · method

```
RoundTrip()
```

AST · строки 46–64

```
48 Объявляет — TestObject obj1 = CreateTestObject(new Random(123));
49 Объявляет — CbObject cbObj1 = CbSerializer.Serialize(obj1);
50 Объявляет — ReadOnlyMemory<byte> mem1 = cbObj1.GetView();
52 Объявляет — TestObject obj2 = CbSerializer.Deserialize<TestObject>(mem1);
53 Объявляет — CbObject cbObj2 = CbSerializer.Serialize(obj2);
54 Объявляет — ReadOnlyMemory<byte> mem2 = cbObj2.GetView();
56 Вызывает Assert.AreEqual(obj1, obj2)
57 Вызывает Assert.IsTrue(mem1.Span.SequenceEqual(mem2.Span))
59 Вызывает Assert.AreEqual("hello", cbObj1.Find("D").AsString())
60 Вызывает Assert.IsFalse(cbObj1.Find(nameof(TestObject.PropertyWithCustomName)).HasValue())
61 Вызывает Assert.IsFalse(cbObj1.Find(nameof(TestObject.IgnoredProperty)).HasValue())
63 Вызывает Assert.AreEqual((int)TestEnum.Value3, cbObj2.Find("Enum").AsInt32())
```

<a id="sym-16315"></a>

## StreamTest

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 67 · method

```
StreamTest()
```

AST · строки 67–90

```
69 Объявляет — TestObject obj1 = CreateTestObject(new Random(123));
71 Объявляет — CbWriter writer = new();
72 Вызывает CbSerializer.Serialize(writer, obj1)
74 Объявляет — byte[] data1 = writer.ToByteArray();
75 Объявляет — byte[] data2;
76 Область использования — using (Stream stream = writer.AsStream())
78   Записывает в data2 значение new byte[stream.Length]
80   Объявляет — int readLength = stream.Read(data2, 0, data2.Length);
81   Вызывает Assert.AreEqual(data2.Length, readLength)
83   Записывает в readLength значение stream.Read(new byte[10], 0, 10)
84   Вызывает Assert.AreEqual(0, readLength)
86 Вызывает Assert.IsTrue(data1.AsSpan().SequenceEqual(data2))
88 Объявляет — TestObject obj2 = CbSerializer.Deserialize<TestObject>(data1);
89 Вызывает Assert.AreEqual(obj1, obj2)
```

<a id="sym-16316"></a>

## CreateTestObject

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 92 · method

```
CreateTestObject(Random random)
```

AST · строки 92–105

```
94 Объявляет — TestObject obj = new();
95 Записывает в obj.A значение random.Next()
96 Записывает в obj.B значение random.NextInt64().ToString()
97 Записывает в obj.C значение IoHash.Compute(Encoding.UTF8.GetBytes(obj.B))
99 Цикл — for (int idx = 0; idx < random.Next(0, 3); idx++)
101   Вызывает obj.Children.Add(CreateTestObject(random))
104 Возвращает obj
```

<a id="sym-16317"></a>

## EmptyObjectSerializationTest

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 117 · method

```
EmptyObjectSerializationTest()
```

AST · строки 117–125

```
119 Вызывает Assert.ThrowsExactly<CbEmptyClassException>(() => CbSerializer.Serialize(new EmptyObject()))
120 Вызывает Assert.ThrowsExactly<CbEmptyClassException>(() => CbSerializer.Deserialize<EmptyObject>(CbField.Empty))
122 Объявляет — EmptyObjectWithAttribute obj2 = new();
123 Объявляет — CbObject cbObj2 = CbSerializer.Serialize(obj2);
124 Вызывает CbSerializer.Deserialize<EmptyObjectWithAttribute>(cbObj2)
```

<a id="sym-16318"></a>

## NullFieldTest

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 137 · method

```
NullFieldTest()
```

AST · строки 137–145

```
139 Объявляет — ObjectWithNullField input = new() { Value = 123 };
140 Объявляет — CbObject obj = CbSerializer.Serialize(input);
142 Объявляет — ObjectWithNullField output = CbSerializer.Deserialize<ObjectWithNullField>(obj.AsField());
143 Вызывает Assert.AreEqual(123, output.Value)
144 Вызывает Assert.AreEqual(null, output.Items)
```

<a id="sym-16319"></a>

## ObjectWithReadOnlyCollectionTest

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 160 · method

```
ObjectWithReadOnlyCollectionTest()
```

AST · строки 160–185

```
162 Объявляет — ObjectWithReadOnlyCollection input = new();
163 Вызывает input.Strings.Add("Hello")
164 Вызывает input.Strings.Add("World")
165 Вызывает input.Integers.Add(1)
166 Вызывает input.Integers.Add(2)
167 Вызывает input.Integers.Add(3)
168 Вызывает input.Integers.Add(4)
169 Вызывает input.Dictionary.Add("hello", 123)
170 Вызывает input.Dictionary.Add("world", 456)
171 Объявляет — CbObject obj = CbSerializer.Serialize(input);
173 Объявляет — ObjectWithReadOnlyCollection output = CbSerializer.Deserialize<ObjectWithReadOnlyCollection>(obj.AsField());
174 Вызывает Assert.AreEqual(2, output.Strings.Count)
175 Вызывает Assert.AreEqual("Hello", output.Strings[0])
176 Вызывает Assert.AreEqual("World", output.Strings[1])
177 Вызывает Assert.AreEqual(4, output.Integers.Count)
178 Вызывает Assert.AreEqual(1, output.Integers[0])
179 Вызывает Assert.AreEqual(2, output.Integers[1])
180 Вызывает Assert.AreEqual(3, output.Integers[2])
181 Вызывает Assert.AreEqual(4, output.Integers[3])
182 Вызывает Assert.AreEqual(2, output.Dictionary.Count)
183 Вызывает Assert.AreEqual(123, output.Dictionary["hello"])
184 Вызывает Assert.AreEqual(456, output.Dictionary["world"])
```

<a id="sym-16320"></a>

## ObjectWithStringDictCollectionTest

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 194 · method

```
ObjectWithStringDictCollectionTest()
```

AST · строки 194–220

```
196 Объявляет — ObjectWithStringDictCollection input = new();
197 Вызывает input.Dictionary.Add("hello", 123)
198 Вызывает input.Dictionary.Add("world", 456)
199 Объявляет — CbObject obj = CbSerializer.Serialize(input);
201 Объявляет — ObjectWithStringDictCollection output = CbSerializer.Deserialize<ObjectWithStringDictCollection>(obj.AsField());
202 Вызывает Assert.AreEqual(2, output.Dictionary.Count)
203 Вызывает Assert.AreEqual(123, output.Dictionary["hello"])
204 Вызывает Assert.AreEqual(456, output.Dictionary["world"])
207 Объявляет — CbWriter writer = new();
208 Вызывает writer.BeginObject()
209 Вызывает writer.BeginObject("d")
210 Вызывает writer.WriteInteger("hello", 123)
211 Вызывает writer.WriteInteger("world", 456)
212 Вызывает writer.EndObject()
213 Вызывает writer.EndObject()
214 Объявляет — CbObject manualCbObject = writer.ToObject();
216 Объявляет — ObjectWithStringDictCollection output2 = CbSerializer.Deserialize<ObjectWithStringDictCollection>(manualCbObject.AsField());
217 Вызывает Assert.AreEqual(2, output2.Dictionary.Count)
218 Вызывает Assert.AreEqual(123, output2.Dictionary["hello"])
219 Вызывает Assert.AreEqual(456, output2.Dictionary["world"])
```

<a id="sym-16321"></a>

## ObjectWithByteArrayTest

Source/Programs/Shared/EpicGames.Serialization.Tests/SerializerTests.cs, строка 229 · method

```
ObjectWithByteArrayTest()
```

AST · строки 229–238

```
231 Объявляет — ObjectWithByteArray input = new();
232 Объявляет — byte[] b = Encoding.ASCII.GetBytes("test-string");
233 Записывает в input.Bytes значение b
234 Объявляет — CbObject obj = CbSerializer.Serialize(input);
236 Объявляет — ObjectWithByteArray output = CbSerializer.Deserialize<ObjectWithByteArray>(obj.AsField());
237 Вызывает CollectionAssert.AreEqual(b, output.Bytes.ToArray())
```

<a id="sym-16322"></a>

## CbConverterAttribute

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 18 · method

```
CbConverterAttribute(Type converterType)
```

Явное объявление · строки 18–18

```
18 Первичный конструктор типа CbConverterAttribute. При создании экземпляра передаются параметры (Type converterType). Вид объявления — class_declaration.
```

<a id="sym-16323"></a>

## ReadObject

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 36 · method

```
ReadObject(CbField field)
```

Явное объявление · строки 36–36

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16324"></a>

## WriteObject

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 43 · method

```
WriteObject(CbWriter writer, object? value)
```

Явное объявление · строки 43–43

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16325"></a>

## WriteNamedObject

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 51 · method

```
WriteNamedObject(CbWriter writer, CbFieldName name, object? value)
```

Явное объявление · строки 51–51

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16326"></a>

## WriteObject

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 63 · method

```
WriteObject(CbWriter writer, object? value)
```

AST · строки 63–63

```
63 Результат выражения — Write(writer, (T)value!)
```

<a id="sym-16327"></a>

## WriteNamedObject

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 66 · method

```
WriteNamedObject(CbWriter writer, CbFieldName name, object? value)
```

AST · строки 66–66

```
66 Результат выражения — WriteNamed(writer, name, (T)value!)
```

<a id="sym-16328"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 73 · method

```
Read(CbField field)
```

Явное объявление · строки 73–73

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16329"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 80 · method

```
Write(CbWriter writer, T value)
```

Явное объявление · строки 80–80

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16330"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 88 · method

```
WriteNamed(CbWriter writer, CbFieldName name, T value)
```

Явное объявление · строки 88–88

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16331"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 122 · method

```
Write(CbWriter writer, T value)
```

AST · строки 122–122

```
122 Результат выражения — s_staticConverter.Write(writer, value)
```

<a id="sym-16332"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 123 · method

```
WriteNamed(CbWriter writer, CbFieldName name, T value)
```

AST · строки 123–123

```
123 Результат выражения — s_staticConverter.WriteNamed(writer, name, value)
```

<a id="sym-16333"></a>

## CbConverterMethodsWrapper

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 129 · method

```
CbConverterMethodsWrapper(TConverter converter)
```

Границы Ctags · строки 129–132

```
131 Записывает в s_staticConverter значение converter
```

<a id="sym-16334"></a>

## GetMethodInfo

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 134 · method

```
GetMethodInfo(Expression<Action> expr)
```

AST · строки 134–137

```
136 Возвращает ((MethodCallExpression)expr.Body).Method
```

<a id="sym-16335"></a>

## CreateWrapper

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 143 · method

```
CreateWrapper(Type type, CbConverter converter)
```

AST · строки 143–147

```
145 Объявляет — Type converterMethodsType = typeof(CbConverterMethodsWrapper<,>).MakeGenericType(converter.GetType(), type);
146 Возвращает (ICbConverterMethods)Activator.CreateInstance(converterMethodsType, [converter])!
```

<a id="sym-16336"></a>

## Get

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 154 · method

```
Get(PropertyInfo property)
```

AST · строки 154–164

```
156 Объявляет — ICbConverterMethods? methods;
157 Если !s_propertyToMethods.TryGetValue(property, out methods)
159   Объявляет — CbConverter converter = CbConverter.GetConverter(property);
160   Записывает в methods значение (converter as ICbConverterMethods) ?? CreateWrapper(property.PropertyType, converter)
161   Вызывает s_propertyToMethods.Add(property, methods)
163 Возвращает methods
```

<a id="sym-16337"></a>

## Get

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 171 · method

```
Get(Type type)
```

AST · строки 171–181

```
173 Объявляет — ICbConverterMethods? methods;
174 Если !s_typeToMethods.TryGetValue(type, out methods)
176   Объявляет — CbConverter converter = CbConverter.GetConverter(type);
177   Записывает в methods значение (converter as ICbConverterMethods) ?? CreateWrapper(type, converter)
178   Вызывает s_typeToMethods.Add(type, methods)
180 Возвращает methods
```

<a id="sym-16338"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 194 · method

```
CreateConverter(Type type)
```

Явное объявление · строки 194–194

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16339"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 265 · method

```
CreateConverter()
```

AST · строки 265–269

```
267 Объявляет — CbConverter converter = GetConverter(typeof(T));
268 Возвращает (converter as CbConverter<T>) ?? new CbConverterWrapper(converter)
```

<a id="sym-16340"></a>

## CbConverterWrapper

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 274 · method

```
CbConverterWrapper(CbConverter inner)
```

Границы Ctags · строки 274–284

```
277 Вложенное определение — public override T Read(CbField field) => (T)inner.ReadObject(field)!;
280 Вложенное определение — public override void Write(CbWriter writer, T value) => inner.WriteObject(writer, value);
283 Вложенное определение — public override void WriteNamed(CbWriter writer, CbFieldName name, T value) => inner.WriteNamedObject(writer, name, value);
```

<a id="sym-16341"></a>

## GetConverter

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 292 · method

```
GetConverter(PropertyInfo property)
```

AST · строки 292–310

```
294 Объявляет — CbConverterAttribute? converterAttribute = property.GetCustomAttribute<CbConverterAttribute>();
295 Если converterAttribute != null
297   Объявляет — Type converterType = converterAttribute.ConverterType;
298   Под блокировкой — lock (s_lockObject)
300     Объявляет — CbConverter? converter;
301     Если !s_propertyToConverter.TryGetValue(property, out converter)
303       Записывает в converter значение (CbConverter?)Activator.CreateInstance(converterType)!
304       Вызывает s_propertyToConverter.Add(property, converter)
306     Возвращает converter
309 Возвращает GetConverter(property.PropertyType)
```

<a id="sym-16342"></a>

## AddConverter

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 317 · method

```
AddConverter(Type type, CbConverter converter)
```

AST · строки 317–323

```
319 Под блокировкой — lock (s_lockObject)
321   Вызывает TypeToConverter.TryAdd(type, converter)
```

<a id="sym-16343"></a>

## GetConverter

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 330 · method

```
GetConverter(Type type)
```

AST · строки 330–363

```
332 Объявляет — CbConverter? converter;
333 Под блокировкой — lock (s_lockObject)
335   Если !TypeToConverter.TryGetValue(type, out converter)
337     Объявляет — CbConverterAttribute? converterAttribute = type.GetCustomAttribute<CbConverterAttribute>();
338     Если converterAttribute != null
340       Объявляет — Type converterType = converterAttribute.ConverterType;
341       Если type.IsGenericType && converterType.IsGenericTypeDefinition
343         Записывает в converterType значение converterType.MakeGenericType(type.GetGenericArguments())
345       Записывает в converter значение (CbConverter?)Activator.CreateInstance(converterType)!
348     Иначе
349       Цикл — for (int idx = ConverterFactories.Count - 1; idx >= 0 && converter == null; idx--)
351         Записывает в converter значение ConverterFactories[idx].CreateConverter(type)
354       Если converter == null
356         Выбрасывает исключение — throw new CbException($"Unable to create converter for {type.Name}");
359     Вызывает TypeToConverter.Add(type, converter!)
362 Возвращает converter
```

<a id="sym-16344"></a>

## GetConverter

Source/Programs/Shared/EpicGames.Serialization/CbConverter.cs, строка 370 · method

```
GetConverter()
```

AST · строки 370–380

```
372 Защищённый блок — try
374   Возвращает CbConverterCache<T>.Instance
376   Обработчик исключения — catch (TypeInitializationException ex) when (ex.InnerException != null)
378     Выбрасывает исключение — throw ex.InnerException;
```

<a id="sym-16345"></a>

## CbBinaryAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 199 · method

```
CbBinaryAttachment(IoHash hash)
```

Границы Ctags с фрагментами · строки 199–240

```
204 Объявляет — public static CbBinaryAttachment Zero
204 Фрагмент с неоднозначным синтаксисом — { get; } =
204 Операция — new CbBinaryAttachment(IoHash.Zero)
209 Объявляет — public IoHash Hash
209 Фрагмент с неоднозначным синтаксисом — { get; } = hash;
212 Вложенное определение — public override string ToString() => Hash.ToString();
215 Вложенное определение — public override bool Equals(object? obj) => obj is CbBinaryAttachment other && Equals(other);
218 Вложенное определение — public bool Equals(CbBinaryAttachment other) => other.Hash == Hash;
221 Вложенное определение — public override int GetHashCode() => Hash.GetHashCode();
224 Вложенное определение — public static bool operator ==(CbBinaryAttachment lhs, CbBinaryAttachment rhs) => lhs.Hash == rhs.Hash;
227 Вложенное определение — public static bool operator !=(CbBinaryAttachment lhs, CbBinaryAttachment rhs) => lhs.Hash != rhs.Hash;
233 Вложенное определение — public static implicit operator CbBinaryAttachment(IoHash hash) => new(hash);
239 Вложенное определение — public static implicit operator IoHash(CbBinaryAttachment attachment) => attachment.Hash;
```

<a id="sym-16346"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 248 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 248–248

```
248 Результат выражения — IoHash.Parse(reader.GetUtf8String())
```

<a id="sym-16347"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 251 · method

```
Write(Utf8JsonWriter writer, CbBinaryAttachment value, JsonSerializerOptions options)
```

AST · строки 251–251

```
251 Результат выражения — writer.WriteStringValue(value.Hash.ToUtf8String().Span)
```

<a id="sym-16348"></a>

## CbObjectAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 273 · method

```
CbObjectAttachment(IoHash hash)
```

Границы Ctags с фрагментами · строки 273–314

```
278 Объявляет — public static CbObjectAttachment Zero
278 Фрагмент с неоднозначным синтаксисом — { get; } =
278 Операция — new CbObjectAttachment(IoHash.Zero)
283 Объявляет — public IoHash Hash
283 Фрагмент с неоднозначным синтаксисом — { get; } = hash;
286 Вложенное определение — public override string ToString() => Hash.ToString();
289 Вложенное определение — public override bool Equals(object? obj) => obj is CbObjectAttachment other && Equals(other);
292 Вложенное определение — public bool Equals(CbObjectAttachment other) => other.Hash == Hash;
295 Вложенное определение — public override int GetHashCode() => Hash.GetHashCode();
298 Вложенное определение — public static bool operator ==(CbObjectAttachment lhs, CbObjectAttachment rhs) => lhs.Hash == rhs.Hash;
301 Вложенное определение — public static bool operator !=(CbObjectAttachment lhs, CbObjectAttachment rhs) => lhs.Hash != rhs.Hash;
307 Вложенное определение — public static implicit operator CbObjectAttachment(IoHash hash) => new(hash);
313 Вложенное определение — public static implicit operator IoHash(CbObjectAttachment attachment) => attachment.Hash;
```

<a id="sym-16349"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 322 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 322–322

```
322 Результат выражения — IoHash.Parse(reader.GetUtf8String())
```

<a id="sym-16350"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 325 · method

```
Write(Utf8JsonWriter writer, CbObjectAttachment value, JsonSerializerOptions options)
```

AST · строки 325–325

```
325 Результат выражения — writer.WriteStringValue(value.Hash.ToUtf8String().Span)
```

<a id="sym-16351"></a>

## GetType

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 371 · method

```
GetType(CbFieldType type)
```

AST · строки 371–374

```
373 Возвращает type & TypeMask
```

<a id="sym-16352"></a>

## GetSerializedType

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 381 · method

```
GetSerializedType(CbFieldType type)
```

AST · строки 381–384

```
383 Возвращает type & SerializedTypeMask
```

<a id="sym-16353"></a>

## HasFieldType

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 391 · method

```
HasFieldType(CbFieldType type)
```

AST · строки 391–394

```
393 Возвращает (type & CbFieldType.HasFieldType) != 0
```

<a id="sym-16354"></a>

## HasFieldName

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 401 · method

```
HasFieldName(CbFieldType type)
```

AST · строки 401–404

```
403 Возвращает (type & CbFieldType.HasFieldName) != 0
```

<a id="sym-16355"></a>

## IsNone

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 411 · method

```
IsNone(CbFieldType type)
```

AST · строки 411–414

```
413 Возвращает GetType(type) == CbFieldType.None
```

<a id="sym-16356"></a>

## IsNull

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 421 · method

```
IsNull(CbFieldType type)
```

AST · строки 421–424

```
423 Возвращает GetType(type) == CbFieldType.Null
```

<a id="sym-16357"></a>

## IsObject

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 431 · method

```
IsObject(CbFieldType type)
```

AST · строки 431–434

```
433 Возвращает (type & ObjectMask) == ObjectBase
```

<a id="sym-16358"></a>

## IsArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 441 · method

```
IsArray(CbFieldType type)
```

AST · строки 441–444

```
443 Возвращает (type & ArrayMask) == ArrayBase
```

<a id="sym-16359"></a>

## IsBinary

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 451 · method

```
IsBinary(CbFieldType type)
```

AST · строки 451–454

```
453 Возвращает GetType(type) == CbFieldType.Binary
```

<a id="sym-16360"></a>

## IsString

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 461 · method

```
IsString(CbFieldType type)
```

AST · строки 461–464

```
463 Возвращает GetType(type) == CbFieldType.String
```

<a id="sym-16361"></a>

## IsInteger

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 471 · method

```
IsInteger(CbFieldType type)
```

AST · строки 471–474

```
473 Возвращает (type & IntegerMask) == IntegerBase
```

<a id="sym-16362"></a>

## IsFloat

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 481 · method

```
IsFloat(CbFieldType type)
```

AST · строки 481–484

```
483 Возвращает (type & FloatMask) == FloatBase
```

<a id="sym-16363"></a>

## IsBool

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 491 · method

```
IsBool(CbFieldType type)
```

AST · строки 491–494

```
493 Возвращает (type & BoolMask) == BoolBase
```

<a id="sym-16364"></a>

## IsObjectAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 501 · method

```
IsObjectAttachment(CbFieldType type)
```

AST · строки 501–504

```
503 Возвращает GetType(type) == CbFieldType.ObjectAttachment
```

<a id="sym-16365"></a>

## IsBinaryAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 511 · method

```
IsBinaryAttachment(CbFieldType type)
```

AST · строки 511–514

```
513 Возвращает GetType(type) == CbFieldType.BinaryAttachment
```

<a id="sym-16366"></a>

## IsAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 521 · method

```
IsAttachment(CbFieldType type)
```

AST · строки 521–524

```
523 Возвращает (type & AttachmentMask) == AttachmentBase
```

<a id="sym-16367"></a>

## IsHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 531 · method

```
IsHash(CbFieldType type)
```

AST · строки 531–534

```
533 Возвращает GetType(type) == CbFieldType.Hash || IsAttachment(type)
```

<a id="sym-16368"></a>

## IsUuid

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 541 · method

```
IsUuid(CbFieldType type)
```

AST · строки 541–544

```
543 Возвращает GetType(type) == CbFieldType.Uuid
```

<a id="sym-16369"></a>

## IsDateTime

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 551 · method

```
IsDateTime(CbFieldType type)
```

AST · строки 551–554

```
553 Возвращает GetType(type) == CbFieldType.DateTime
```

<a id="sym-16370"></a>

## IsTimeSpan

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 561 · method

```
IsTimeSpan(CbFieldType type)
```

AST · строки 561–564

```
563 Возвращает GetType(type) == CbFieldType.TimeSpan
```

<a id="sym-16371"></a>

## IsObjectId

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 571 · method

```
IsObjectId(CbFieldType type)
```

AST · строки 571–574

```
573 Возвращает GetType(type) == CbFieldType.ObjectId
```

<a id="sym-16372"></a>

## HasFields

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 581 · method

```
HasFields(CbFieldType type)
```

AST · строки 581–585

```
583 Объявляет — CbFieldType noFlags = GetType(type);
584 Возвращает noFlags >= CbFieldType.Object && noFlags <= CbFieldType.UniformArray
```

<a id="sym-16373"></a>

## HasUniformFields

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 592 · method

```
HasUniformFields(CbFieldType type)
```

AST · строки 592–596

```
594 Объявляет — CbFieldType localType = GetType(type);
595 Возвращает localType == CbFieldType.UniformObject || localType == CbFieldType.UniformArray
```

<a id="sym-16374"></a>

## MayContainAttachments

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 601 · method

```
MayContainAttachments(CbFieldType type)
```

AST · строки 601–604

```
603 Возвращает IsObject(type) | IsArray(type) | IsAttachment(type)
```

<a id="sym-16375"></a>

## CbField

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 723 · method

```
CbField()
```

Границы Ctags · строки 723–726

```
725 Пустое тело функции.
```

<a id="sym-16376"></a>

## CbField

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 732 · method

```
CbField(CbField other)
```

Границы Ctags · строки 732–739

```
734 Записывает в TypeWithFlags значение other.TypeWithFlags
735 Записывает в Memory значение other.Memory
736 Записывает в _nameLen значение other._nameLen
737 Записывает в _payloadOffset значение other._payloadOffset
738 Записывает в Error значение other.Error
```

<a id="sym-16377"></a>

## CbField

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 746 · method

```
CbField(ReadOnlyMemory<byte> data, CbFieldType type = CbFieldType.HasFieldType)
```

Границы Ctags · строки 746–766

```
748 Объявляет — int offset = 0;
749 Если CbFieldUtils.HasFieldType(type)
751   Записывает в type значение (CbFieldType)data.Span[offset] | CbFieldType.HasFieldType
752   Операция — offset++
755 Если CbFieldUtils.HasFieldName(type)
757   Записывает в _nameLen значение (int)VarInt.ReadUnsigned(data.Slice(offset).Span, out int nameLenByteCount)
758   Обновляет offset операцией += с nameLenByteCount + _nameLen
761 Записывает в Memory значение data
762 Записывает в TypeWithFlags значение type
763 Записывает в _payloadOffset значение offset
765 Записывает в Memory значение Memory.Slice(0, (int)Math.Min((ulong)Memory.Length, (ulong)_payloadOffset + GetPayloadSize()))
```

<a id="sym-16378"></a>

## GetName

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 830 · method

```
GetName()
```

AST · строки 830–830

```
830 Результат выражения — Name
```

<a id="sym-16379"></a>

## AsObject

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 836 · method

```
AsObject()
```

AST · строки 836–848

```
838 Если CbFieldUtils.IsObject(TypeWithFlags)
840   Записывает в Error значение CbFieldError.None
841   Возвращает CbObject.FromFieldNoCheck(this)
844 Иначе
845   Записывает в Error значение CbFieldError.TypeError
846   Возвращает CbObject.Empty
```

<a id="sym-16380"></a>

## AsArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 854 · method

```
AsArray()
```

AST · строки 854–866

```
856 Если CbFieldUtils.IsArray(TypeWithFlags)
858   Записывает в Error значение CbFieldError.None
859   Возвращает CbArray.FromFieldNoCheck(this)
862 Иначе
863   Записывает в Error значение CbFieldError.TypeError
864   Возвращает CbArray.Empty
```

<a id="sym-16381"></a>

## AsBinary

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 872 · method

```
AsBinary()
```

AST · строки 872–875

```
874 Возвращает AsBinary(ReadOnlyMemory<byte>.Empty)
```

<a id="sym-16382"></a>

## AsBinary

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 881 · method

```
AsBinary(ReadOnlyMemory<byte> defaultValue)
```

AST · строки 881–895

```
883 Если CbFieldUtils.IsBinary(TypeWithFlags)
885   Записывает в Error значение CbFieldError.None
887   Объявляет — ulong length = VarInt.ReadUnsigned(Payload.Span, out int bytesRead);
888   Возвращает Payload.Slice(bytesRead, (int)length)
891 Иначе
892   Записывает в Error значение CbFieldError.TypeError
893   Возвращает defaultValue
```

<a id="sym-16383"></a>

## AsBinaryArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 901 · method

```
AsBinaryArray()
```

AST · строки 901–904

```
903 Возвращает AsBinaryArray([])
```

<a id="sym-16384"></a>

## AsBinaryArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 910 · method

```
AsBinaryArray(byte[] defaultValue)
```

AST · строки 910–913

```
912 Возвращает AsBinary(defaultValue).ToArray()
```

<a id="sym-16385"></a>

## AsString

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 919 · method

```
AsString()
```

AST · строки 919–919

```
919 Результат выражения — AsUtf8String().ToString()
```

<a id="sym-16386"></a>

## AsString

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 925 · method

```
AsString(string defaultValue)
```

AST · строки 925–925

```
925 Результат выражения — AsUtf8String(new Utf8String(defaultValue)).ToString()
```

<a id="sym-16387"></a>

## AsUtf8String

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 931 · method

```
AsUtf8String()
```

AST · строки 931–934

```
933 Возвращает AsUtf8String(default)
```

<a id="sym-16388"></a>

## AsUtf8String

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 941 · method

```
AsUtf8String(Utf8String defaultValue)
```

AST · строки 941–962

```
943 Если CbFieldUtils.IsString(TypeWithFlags)
945   Объявляет — ulong valueSize = VarInt.ReadUnsigned(Payload.Span, out int valueSizeByteCount);
946   Если valueSize >= (1UL << 31)
948     Записывает в Error значение CbFieldError.RangeError
949     Возвращает defaultValue
952   Иначе
953     Записывает в Error значение CbFieldError.None
954     Возвращает new Utf8String(Payload.Slice(valueSizeByteCount, (int)valueSize))
958 Иначе
959   Записывает в Error значение CbFieldError.TypeError
960   Возвращает defaultValue
```

<a id="sym-16389"></a>

## AsInt8

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 967 · method

```
AsInt8(sbyte defaultValue = 0)
```

AST · строки 967–970

```
969 Возвращает (sbyte)AsInteger((ulong)defaultValue, 7, true)
```

<a id="sym-16390"></a>

## AsInt16

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 975 · method

```
AsInt16(short defaultValue = 0)
```

AST · строки 975–978

```
977 Возвращает (short)AsInteger((ulong)defaultValue, 15, true)
```

<a id="sym-16391"></a>

## AsInt32

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 983 · method

```
AsInt32()
```

AST · строки 983–986

```
985 Возвращает AsInt32(0)
```

<a id="sym-16392"></a>

## AsInt32

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 991 · method

```
AsInt32(int defaultValue)
```

AST · строки 991–994

```
993 Возвращает (int)AsInteger((ulong)defaultValue, 31, true)
```

<a id="sym-16393"></a>

## AsInt64

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 999 · method

```
AsInt64()
```

AST · строки 999–1002

```
1001 Возвращает AsInt64(0)
```

<a id="sym-16394"></a>

## AsInt64

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1007 · method

```
AsInt64(long defaultValue)
```

AST · строки 1007–1010

```
1009 Возвращает (long)AsInteger((ulong)defaultValue, 63, true)
```

<a id="sym-16395"></a>

## AsUInt8

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1015 · method

```
AsUInt8(byte defaultValue = 0)
```

AST · строки 1015–1018

```
1017 Возвращает (byte)AsInteger(defaultValue, 8, false)
```

<a id="sym-16396"></a>

## AsUInt16

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1023 · method

```
AsUInt16(ushort defaultValue = 0)
```

AST · строки 1023–1026

```
1025 Возвращает (ushort)AsInteger(defaultValue, 16, false)
```

<a id="sym-16397"></a>

## AsUInt32

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1031 · method

```
AsUInt32()
```

AST · строки 1031–1034

```
1033 Возвращает AsUInt32(0)
```

<a id="sym-16398"></a>

## AsUInt32

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1039 · method

```
AsUInt32(uint defaultValue)
```

AST · строки 1039–1042

```
1041 Возвращает (uint)AsInteger(defaultValue, 32, false)
```

<a id="sym-16399"></a>

## AsUInt64

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1047 · method

```
AsUInt64()
```

AST · строки 1047–1050

```
1049 Возвращает AsUInt64(0)
```

<a id="sym-16400"></a>

## AsUInt64

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1055 · method

```
AsUInt64(ulong defaultValue)
```

AST · строки 1055–1058

```
1057 Возвращает (ulong)AsInteger(defaultValue, 64, false)
```

<a id="sym-16401"></a>

## AsInteger

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1067 · method

```
AsInteger(ulong defaultValue, int magnitudeBits, bool isSigned)
```

AST · строки 1067–1094

```
1069 Если CbFieldUtils.IsInteger(TypeWithFlags)
1072   Объявляет — ulong outOfRangeMask = ~(ulong)1 << (magnitudeBits - 1);
1073   Объявляет — ulong isNegative = (ulong)(byte)(TypeWithFlags) & 1;
1075   Объявляет — ulong magnitude = VarInt.ReadUnsigned(Payload.Span, out _);
1076   Объявляет — ulong value = magnitude ^ (ulong)-(long)(isNegative);
1078   Если (magnitude & outOfRangeMask) == 0 && (isNegative == 0 || isSigned)
1080     Записывает в Error значение CbFieldError.None
1081     Возвращает value
1084   Иначе
1085     Записывает в Error значение CbFieldError.RangeError
1086     Возвращает defaultValue
1090 Иначе
1091   Записывает в Error значение CbFieldError.TypeError
1092   Возвращает defaultValue
```

<a id="sym-16402"></a>

## AsFloat

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1101 · method

```
AsFloat(float defaultValue = 0.0f)
```

AST · строки 1101–1126

```
1103 Выбор ветви — switch (GetType())
1104   Операция — { case CbFieldType.IntegerPositive: case CbFieldType.IntegerNegative: { ulong isNegative = (ulong)TypeWithFlags & 1; ulong outOfRangeMask = ~((1UL << /*FLT_MANT_DIG*/ 24) - 1); ulong magnitude = VarInt.ReadUnsigned(Payload.Span, out _) + isNegative; bool isInRange = (magnitude & outOfRangeMask) == 0; Error = isInRange ? CbFieldError.None : CbFieldError.RangeError; return isInRange ? (float)((isNegative != 0) ? (float)-(long)magnitude : (float)magnitude) : defaultValue; } case CbFieldType.Float32: Error = CbFieldError.None; return BitConverter.Int32BitsToSingle(BinaryPrimitives.ReadInt32BigEndian(Payload.Span)); case CbFieldType.Float64: Error = CbFieldError.RangeError; return defaultValue; default: Error = CbFieldError.TypeError; return defaultValue; }
```

<a id="sym-16403"></a>

## AsDouble

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1132 · method

```
AsDouble()
```

AST · строки 1132–1132

```
1132 Результат выражения — AsDouble(0.0)
```

<a id="sym-16404"></a>

## AsDouble

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1139 · method

```
AsDouble(double defaultValue)
```

AST · строки 1139–1168

```
1141 Выбор ветви — switch (GetType())
1142   Операция — { case CbFieldType.IntegerPositive: case CbFieldType.IntegerNegative: { ulong isNegative = (ulong)TypeWithFlags & 1; ulong outOfRangeMask = ~((1UL << /*DBL_MANT_DIG*/ 53) - 1); ulong magnitude = VarInt.ReadUnsigned(Payload.Span, out _) + isNegative; bool isInRange = (magnitude & outOfRangeMask) == 0; Error = isInRange ? CbFieldError.None : CbFieldError.RangeError; return isInRange ? (double)((isNegative != 0) ? (double)-(long)magnitude : (double)magnitude) : defaultValue; } case CbFieldType.Float32: { Error = CbFieldError.None; return BitConverter.Int32BitsToSingle(BinaryPrimitives.ReadInt32BigEndian(Payload.Span)); } case CbFieldType.Float64: { Error = CbFieldError.None; return BitConverter.Int64BitsToDouble(BinaryPrimitives.ReadInt64BigEndian(Payload.Span)); } default: Error = CbFieldError.TypeError; return defaultValue; }
```

<a id="sym-16405"></a>

## AsBool

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1174 · method

```
AsBool()
```

AST · строки 1174–1174

```
1174 Результат выражения — AsBool(false)
```

<a id="sym-16406"></a>

## AsBool

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1181 · method

```
AsBool(bool defaultValue)
```

AST · строки 1181–1195

```
1183 Выбор ветви — switch (GetType())
1184   Операция — { case CbFieldType.BoolTrue: Error = CbFieldError.None; return true; case CbFieldType.BoolFalse: Error = CbFieldError.None; return false; default: Error = CbFieldError.TypeError; return defaultValue; }
```

<a id="sym-16407"></a>

## AsObjectAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1201 · method

```
AsObjectAttachment()
```

AST · строки 1201–1201

```
1201 Результат выражения — AsObjectAttachment(CbObjectAttachment.Zero)
```

<a id="sym-16408"></a>

## AsObjectAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1208 · method

```
AsObjectAttachment(CbObjectAttachment defaultValue)
```

AST · строки 1208–1220

```
1210 Если CbFieldUtils.IsObjectAttachment(TypeWithFlags)
1212   Записывает в Error значение CbFieldError.None
1213   Возвращает new IoHash(Payload.Span)
1216 Иначе
1217   Записывает в Error значение CbFieldError.TypeError
1218   Возвращает defaultValue
```

<a id="sym-16409"></a>

## AsBinaryAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1226 · method

```
AsBinaryAttachment()
```

AST · строки 1226–1226

```
1226 Результат выражения — AsBinaryAttachment(CbBinaryAttachment.Zero)
```

<a id="sym-16410"></a>

## AsBinaryAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1233 · method

```
AsBinaryAttachment(CbBinaryAttachment defaultValue)
```

AST · строки 1233–1245

```
1235 Если CbFieldUtils.IsBinaryAttachment(TypeWithFlags)
1237   Записывает в Error значение CbFieldError.None
1238   Возвращает new IoHash(Payload.Span)
1241 Иначе
1242   Записывает в Error значение CbFieldError.TypeError
1243   Возвращает defaultValue
```

<a id="sym-16411"></a>

## AsAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1251 · method

```
AsAttachment()
```

AST · строки 1251–1251

```
1251 Результат выражения — AsAttachment(IoHash.Zero)
```

<a id="sym-16412"></a>

## AsAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1258 · method

```
AsAttachment(IoHash defaultValue)
```

AST · строки 1258–1270

```
1260 Если CbFieldUtils.IsAttachment(TypeWithFlags)
1262   Записывает в Error значение CbFieldError.None
1263   Возвращает new IoHash(Payload.Span)
1266 Иначе
1267   Записывает в Error значение CbFieldError.TypeError
1268   Возвращает defaultValue
```

<a id="sym-16413"></a>

## AsHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1276 · method

```
AsHash()
```

AST · строки 1276–1276

```
1276 Результат выражения — AsHash(IoHash.Zero)
```

<a id="sym-16414"></a>

## AsHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1283 · method

```
AsHash(IoHash defaultValue)
```

AST · строки 1283–1295

```
1285 Если CbFieldUtils.IsHash(TypeWithFlags)
1287   Записывает в Error значение CbFieldError.None
1288   Возвращает new IoHash(Payload.Span)
1291 Иначе
1292   Записывает в Error значение CbFieldError.TypeError
1293   Возвращает defaultValue
```

<a id="sym-16415"></a>

## AsUuid

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1302 · method

```
AsUuid(Guid defaultValue = default)
```

AST · строки 1302–1320

```
1304 Если CbFieldUtils.IsUuid(TypeWithFlags)
1306   Записывает в Error значение CbFieldError.None
1308   Объявляет — ReadOnlySpan<byte> span = Payload.Span;
1309   Объявляет — uint a = BinaryPrimitives.ReadUInt32BigEndian(span);
1310   Объявляет — ushort b = BinaryPrimitives.ReadUInt16BigEndian(span.Slice(4));
1311   Объявляет — ushort c = BinaryPrimitives.ReadUInt16BigEndian(span.Slice(6));
1313   Возвращает new Guid(a, b, c, span[8], span[9], span[10], span[11], span[12], span[13], span[14], span[15])
1316 Иначе
1317   Записывает в Error значение CbFieldError.TypeError
1318   Возвращает defaultValue
```

<a id="sym-16416"></a>

## AsUuid

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1326 · method

```
AsUuid()
```

AST · строки 1326–1326

```
1326 Результат выражения — AsUuid(Guid.Empty)
```

<a id="sym-16417"></a>

## AsDateTimeTicks

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1333 · method

```
AsDateTimeTicks(long defaultValue = 0)
```

AST · строки 1333–1345

```
1335 Если CbFieldUtils.IsDateTime(TypeWithFlags)
1337   Записывает в Error значение CbFieldError.None
1338   Возвращает BinaryPrimitives.ReadInt64BigEndian(Payload.Span)
1341 Иначе
1342   Записывает в Error значение CbFieldError.TypeError
1343   Возвращает defaultValue
```

<a id="sym-16418"></a>

## AsDateTime

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1351 · method

```
AsDateTime()
```

AST · строки 1351–1354

```
1353 Возвращает AsDateTime(new DateTime(0, DateTimeKind.Utc))
```

<a id="sym-16419"></a>

## AsDateTime

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1361 · method

```
AsDateTime(DateTime defaultValue)
```

AST · строки 1361–1364

```
1363 Возвращает new DateTime(AsDateTimeTicks(defaultValue.ToUniversalTime().Ticks), DateTimeKind.Utc)
```

<a id="sym-16420"></a>

## AsTimeSpanTicks

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1371 · method

```
AsTimeSpanTicks(long defaultValue = 0)
```

AST · строки 1371–1383

```
1373 Если CbFieldUtils.IsTimeSpan(TypeWithFlags)
1375   Записывает в Error значение CbFieldError.None
1376   Возвращает BinaryPrimitives.ReadInt64BigEndian(Payload.Span)
1379 Иначе
1380   Записывает в Error значение CbFieldError.TypeError
1381   Возвращает defaultValue
```

<a id="sym-16421"></a>

## AsTimeSpan

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1390 · method

```
AsTimeSpan(TimeSpan defaultValue = default)
```

AST · строки 1390–1390

```
1390 Результат выражения — new(AsTimeSpanTicks(defaultValue.Ticks))
```

<a id="sym-16422"></a>

## AsObjectId

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1396 · method

```
AsObjectId()
```

AST · строки 1396–1396

```
1396 Результат выражения — AsObjectId(CbObjectId.Zero)
```

<a id="sym-16423"></a>

## AsObjectId

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1403 · method

```
AsObjectId(CbObjectId defaultValue)
```

AST · строки 1403–1416

```
1405 Если CbFieldUtils.IsObjectId(TypeWithFlags)
1407   Записывает в Error значение CbFieldError.None
1409   Возвращает new CbObjectId(Payload.Span)
1412 Иначе
1413   Записывает в Error значение CbFieldError.TypeError
1414   Возвращает defaultValue
```

<a id="sym-16424"></a>

## HasName

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1419 · method

```
HasName()
```

AST · строки 1419–1419

```
1419 Результат выражения — CbFieldUtils.HasFieldName(TypeWithFlags)
```

<a id="sym-16425"></a>

## IsNull

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1422 · method

```
IsNull()
```

AST · строки 1422–1422

```
1422 Результат выражения — CbFieldUtils.IsNull(TypeWithFlags)
```

<a id="sym-16426"></a>

## IsObject

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1425 · method

```
IsObject()
```

AST · строки 1425–1425

```
1425 Результат выражения — CbFieldUtils.IsObject(TypeWithFlags)
```

<a id="sym-16427"></a>

## IsArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1428 · method

```
IsArray()
```

AST · строки 1428–1428

```
1428 Результат выражения — CbFieldUtils.IsArray(TypeWithFlags)
```

<a id="sym-16428"></a>

## IsBinary

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1431 · method

```
IsBinary()
```

AST · строки 1431–1431

```
1431 Результат выражения — CbFieldUtils.IsBinary(TypeWithFlags)
```

<a id="sym-16429"></a>

## IsString

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1434 · method

```
IsString()
```

AST · строки 1434–1434

```
1434 Результат выражения — CbFieldUtils.IsString(TypeWithFlags)
```

<a id="sym-16430"></a>

## IsInteger

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1437 · method

```
IsInteger()
```

AST · строки 1437–1437

```
1437 Результат выражения — CbFieldUtils.IsInteger(TypeWithFlags)
```

<a id="sym-16431"></a>

## IsFloat

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1440 · method

```
IsFloat()
```

AST · строки 1440–1440

```
1440 Результат выражения — CbFieldUtils.IsFloat(TypeWithFlags)
```

<a id="sym-16432"></a>

## IsBool

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1443 · method

```
IsBool()
```

AST · строки 1443–1443

```
1443 Результат выражения — CbFieldUtils.IsBool(TypeWithFlags)
```

<a id="sym-16433"></a>

## IsObjectAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1446 · method

```
IsObjectAttachment()
```

AST · строки 1446–1446

```
1446 Результат выражения — CbFieldUtils.IsObjectAttachment(TypeWithFlags)
```

<a id="sym-16434"></a>

## IsBinaryAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1449 · method

```
IsBinaryAttachment()
```

AST · строки 1449–1449

```
1449 Результат выражения — CbFieldUtils.IsBinaryAttachment(TypeWithFlags)
```

<a id="sym-16435"></a>

## IsAttachment

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1452 · method

```
IsAttachment()
```

AST · строки 1452–1452

```
1452 Результат выражения — CbFieldUtils.IsAttachment(TypeWithFlags)
```

<a id="sym-16436"></a>

## IsHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1455 · method

```
IsHash()
```

AST · строки 1455–1455

```
1455 Результат выражения — CbFieldUtils.IsHash(TypeWithFlags)
```

<a id="sym-16437"></a>

## IsUuid

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1458 · method

```
IsUuid()
```

AST · строки 1458–1458

```
1458 Результат выражения — CbFieldUtils.IsUuid(TypeWithFlags)
```

<a id="sym-16438"></a>

## IsDateTime

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1461 · method

```
IsDateTime()
```

AST · строки 1461–1461

```
1461 Результат выражения — CbFieldUtils.IsDateTime(TypeWithFlags)
```

<a id="sym-16439"></a>

## IsTimeSpan

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1464 · method

```
IsTimeSpan()
```

AST · строки 1464–1464

```
1464 Результат выражения — CbFieldUtils.IsTimeSpan(TypeWithFlags)
```

<a id="sym-16440"></a>

## IsObjectId

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1467 · method

```
IsObjectId()
```

AST · строки 1467–1467

```
1467 Результат выражения — CbFieldUtils.IsObjectId(TypeWithFlags)
```

<a id="sym-16441"></a>

## HasValue

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1481 · method

```
HasValue()
```

AST · строки 1481–1481

```
1481 Результат выражения — !CbFieldUtils.IsNone(TypeWithFlags)
```

<a id="sym-16442"></a>

## HasError

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1486 · method

```
HasError()
```

AST · строки 1486–1486

```
1486 Результат выражения — Error != CbFieldError.None
```

<a id="sym-16443"></a>

## GetError

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1489 · method

```
GetError()
```

AST · строки 1489–1489

```
1489 Результат выражения — Error
```

<a id="sym-16444"></a>

## GetSize

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1495 · method

```
GetSize()
```

AST · строки 1495–1495

```
1495 Результат выражения — sizeof(CbFieldType) + GetViewNoType().Length
```

<a id="sym-16445"></a>

## GetHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1501 · method

```
GetHash()
```

AST · строки 1501–1512

```
1503 Область использования — using (Blake3.Hasher hasher = Blake3.Hasher.New())
1505   Вызывает AppendHash(hasher)
1507   Объявляет — byte[] hash = new byte[32];
1508   Вызывает hasher.Finalize(hash)
1510   Возвращает new Blake3Hash(hash)
```

<a id="sym-16446"></a>

## AppendHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1518 · method

```
AppendHash(Blake3.Hasher hasher)
```

AST · строки 1518–1524

```
1520 Объявляет — Span<byte> data = [(byte)CbFieldUtils.GetSerializedType(TypeWithFlags)];
1521 Вызывает hasher.Update(data)
1523 Вызывает hasher.Update(GetViewNoType().Span)
```

<a id="sym-16447"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1527 · method

```
GetHashCode()
```

AST · строки 1527–1527

```
1527 Результат выражения — throw new NotImplementedException()
```

<a id="sym-16448"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1552 · method

```
CopyTo(Span<byte> buffer)
```

AST · строки 1552–1556

```
1554 Записывает в buffer[0] значение (byte)CbFieldUtils.GetSerializedType(TypeWithFlags)
1555 Вызывает GetViewNoType().Span.CopyTo(buffer.Slice(1))
```

<a id="sym-16449"></a>

## IterateAttachments

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1562 · method

```
IterateAttachments(Action<CbField> visitor)
```

AST · строки 1562–1579

```
1564 Выбор ветви — switch (GetType())
1565   Операция — { case CbFieldType.Object: case CbFieldType.UniformObject: CbObject.FromFieldNoCheck(this).IterateAttachments(visitor); break; case CbFieldType.Array: case CbFieldType.UniformArray: CbArray.FromFieldNoCheck(this).IterateAttachments(visitor); break; case CbFieldType.ObjectAttachment: case CbFieldType.BinaryAttachment: visitor(this); break; }
```

<a id="sym-16450"></a>

## TryGetView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1589 · method

```
TryGetView(out ReadOnlyMemory<byte> outView)
```

AST · строки 1589–1601

```
1591 Если CbFieldUtils.HasFieldType(TypeWithFlags)
1593   Записывает в outView значение Memory
1594   Возвращает true
1597 Иначе
1598   Записывает в outView значение ReadOnlyMemory<byte>.Empty
1599   Возвращает false
```

<a id="sym-16451"></a>

## CreateIterator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1616 · method

```
CreateIterator()
```

AST · строки 1616–1641

```
1618 Объявляет — CbFieldType localTypeWithFlags = TypeWithFlags;
1619 Если CbFieldUtils.HasFields(localTypeWithFlags)
1621   Объявляет — ReadOnlyMemory<byte> payloadBytes = Payload;
1622   Объявляет — int payloadSizeByteCount;
1623   Объявляет — int payloadSize = (int)VarInt.ReadUnsigned(payloadBytes.Span, out payloadSizeByteCount);
1624   Записывает в payloadBytes значение payloadBytes.Slice(payloadSizeByteCount)
1625   Объявляет — int numByteCount = CbFieldUtils.IsArray(localTypeWithFlags) ? (int)VarInt.Measure(payloadBytes.Span) : 0;
1626   Если payloadSize > numByteCount
1628     Записывает в payloadBytes значение payloadBytes.Slice(numByteCount)
1630     Объявляет — CbFieldType uniformType = CbFieldType.HasFieldType;
1631     Если CbFieldUtils.HasUniformFields(TypeWithFlags)
1633       Записывает в uniformType значение (CbFieldType)payloadBytes.Span[0]
1634       Записывает в payloadBytes значение payloadBytes.Slice(1)
1637     Возвращает new CbFieldIterator(payloadBytes, uniformType)
1640 Возвращает new CbFieldIterator(ReadOnlyMemory<byte>.Empty, CbFieldType.HasFieldType)
```

<a id="sym-16452"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1644 · method

```
GetEnumerator()
```

AST · строки 1644–1650

```
1646 Цикл — for (CbFieldIterator iter = CreateIterator(); iter; iter.MoveNext())
1648   Передаёт управление итератору — yield return iter.Current;
```

<a id="sym-16453"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1653 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16454"></a>

## GetViewNoType

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1659 · method

```
GetViewNoType()
```

AST · строки 1659–1663

```
1661 Объявляет — int nameSize = CbFieldUtils.HasFieldName(TypeWithFlags) ? _nameLen + (int)VarInt.MeasureUnsigned((uint)_nameLen) : 0;
1662 Возвращает Memory.Slice(_payloadOffset - nameSize)
```

<a id="sym-16455"></a>

## GetPayloadView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1674 · method

```
GetPayloadView()
```

AST · строки 1674–1674

```
1674 Результат выражения — Memory.Slice(_payloadOffset)
```

<a id="sym-16456"></a>

## GetType

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1679 · method

```
GetType()
```

AST · строки 1679–1679

```
1679 Результат выражения — CbFieldUtils.GetType(TypeWithFlags)
```

<a id="sym-16457"></a>

## GetTypeWithFlags

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1684 · method

```
GetTypeWithFlags()
```

AST · строки 1684–1684

```
1684 Результат выражения — TypeWithFlags
```

<a id="sym-16458"></a>

## GetPayloadSize

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1690 · method

```
GetPayloadSize()
```

AST · строки 1690–1733

```
1692 Выбор ветви — switch (GetType())
1693   Операция — { case CbFieldType.None: case CbFieldType.Null: return 0; case CbFieldType.Object: case CbFieldType.UniformObject: case CbFieldType.Array: case CbFieldType.UniformArray: case CbFieldType.Binary: case CbFieldType.String: { ulong payloadSize = VarInt.ReadUnsigned(Payload.Span, out int bytesRead); return payloadSize + (ulong)bytesRead; } case CbFieldType.IntegerPositive: case CbFieldType.IntegerNegative: { return (ulong)VarInt.Measure(Payload.Span); } case CbFieldType.Float32: return 4; case CbFieldType.Float64: return 8; case CbFieldType.BoolFalse: case CbFieldType.BoolTrue: return 0; case CbFieldType.ObjectAttachment: case CbFieldType.BinaryAttachment: case CbFieldType.Hash: return 20; case CbFieldType.Uuid: return 16; case CbFieldType.DateTime: case CbFieldType.TimeSpan: return 8; case CbFieldType.ObjectId: return 12; default: return 0; }
```

<a id="sym-16459"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1752 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 1752–1755

```
1754 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16460"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1758 · method

```
Write(Utf8JsonWriter writer, CbField field, JsonSerializerOptions options)
```

AST · строки 1758–1761

```
1760 Вызывает WriteField(writer, field, options)
```

<a id="sym-16461"></a>

## WriteField

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1770 · method

```
WriteField(Utf8JsonWriter writer, CbField field, JsonSerializerOptions options)
```

AST · строки 1770–1935

```
1772 Выбор ветви — switch (field.GetType())
1773   Операция — { case CbFieldType.Null: if (field.HasName()) { writer.WriteNull(field.Name.Span); } else { writer.WriteNullValue(); } break; case CbFieldType.Object: case CbFieldType.UniformObject: if (field.HasName()) { writer.WriteStartObject(field.Name.Span); } else { writer.WriteStartObject(); } foreach (CbField member in field.AsObject()) { WriteField(writer, member, options); } writer.WriteEndObject(); break; case CbFieldType.Array: case CbFieldType.UniformArray: if (field.HasName()) { writer.WriteStartArray(field.Name.Span); } else { writer.WriteStartArray(); } foreach (CbField element in field.AsArray()) { WriteField(writer, element, options); } writer.WriteEndArray(); break; case CbFieldType.Binary: if (field.HasName()) { writer.WriteBase64String(field.Name.Span, field.AsBinary().Span); } else { writer.WriteBase64StringValue(field.AsBinary().Span); } break; case CbFieldType.String: if (field.HasName()) { writer.WriteString(field.Name.Span, field.AsUtf8String().Span); } else { writer.WriteStringValue(field.AsUtf8String().Span); } break; case CbFieldType.IntegerPositive: if (field.HasName()) { writer.WriteNumber(field.Name.Span, field.AsUInt64()); } else { writer.WriteNumberValue(field.AsUInt64()); } break; case CbFieldType.IntegerNegative: if (field.HasName()) { writer.WriteNumber(field.Name.Span, field.AsInt64()); } else { writer.WriteNumberValue(field.AsInt64()); } break; case CbFieldType.Float32: case CbFieldType.Float64: if (field.HasName()) { writer.WriteNumber(field.Name.Span, field.AsDouble()); } else { writer.WriteNumberValue(field.AsDouble()); } break; case CbFieldType.BoolFalse: case CbFieldType.BoolTrue: if (field.HasName()) { writer.WriteBoolean(field.Name.Span, field.AsBool()); } else { writer.WriteBooleanValue(field.AsBool()); } break; case CbFieldType.ObjectAttachment: case CbFieldType.BinaryAttachment: case CbFieldType.Hash: if (field.HasName()) { writer.WriteString(field.Name.Span, field.AsHash().ToString()); } else { writer.WriteStringValue(field.AsHash().ToString()); } break; case CbFieldType.ObjectId: if (field.HasName()) { writer.WriteString(field.Name.Span, field.AsObjectId().ToString()); } else { writer.WriteStringValue(field.AsObjectId().ToString()); } break; case CbFieldType.Uuid: if (field.HasName()) { writer.WriteString(field.Name.Span, field.AsUuid().ToString()); } else { writer.WriteStringValue(field.AsUuid().ToString()); } break; case CbFieldType.DateTime: if (field.HasName()) { writer.WriteNumber(field.Name.Span, field.AsDateTimeTicks()); } else { writer.WriteNumberValue(field.AsDateTimeTicks()); } break; case CbFieldType.TimeSpan: if (field.HasName()) { writer.WriteNumber(field.Name.Span, field.AsTimeSpanTicks()); } else { writer.WriteNumberValue(field.AsTimeSpanTicks()); } break; default: throw new NotImplementedException($"Unhandled type '{field.GetType()}' in cb-json converter"); }
```

<a id="sym-16462"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1944 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 1944–1951

```
1946 Объявляет — CbWriter writer = new();
1948 Объявляет — using JsonDocument doc = JsonDocument.ParseValue(ref reader);
1949 Вызывает CbJsonReader.ReadJsonField(doc.RootElement, null, writer)
1950 Возвращает writer.ToObject()
```

<a id="sym-16463"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1954 · method

```
Write(Utf8JsonWriter writer, CbObject o, JsonSerializerOptions options)
```

AST · строки 1954–1963

```
1956 Вызывает writer.WriteStartObject()
1958 Перебор — foreach (CbField member in o)
1960   Вызывает CbFieldJsonConverter.WriteField(writer, member, options)
1962 Вызывает writer.WriteEndObject()
```

<a id="sym-16464"></a>

## CbFieldEnumerator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 1970 · method

```
CbFieldEnumerator(ReadOnlyMemory<byte> data, CbFieldType uniformType)
```

Границы Ctags с фрагментами · строки 1970–2013

```
1974 Объявляет — public CbField Current
1974 Фрагмент с неоднозначным синтаксисом — get
1974 Операция — ;
1974 Объявляет — private set;
1974 Фрагмент с неоднозначным синтаксисом — =
1974 Операция — null!
1977 Фрагмент с неоднозначным синтаксисом — object? IEnumerator.Current => Current
1977 Операция — ;
1980 Вложенное определение — public void Dispose()
1985 Вложенное определение — public void Reset()
1991 Вложенное определение — public bool MoveNext()
2009 Вложенное определение — public CbFieldEnumerator Clone()
```

<a id="sym-16465"></a>

## CbFieldIterator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2038 · method

```
CbFieldIterator()
```

Границы Ctags · строки 2038–2041

```
2040 Пустое тело функции.
```

<a id="sym-16466"></a>

## CbFieldIterator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2047 · method

```
CbFieldIterator(CbField field)
```

Границы Ctags · строки 2047–2051

```
2049 Записывает в _nextData значение ReadOnlyMemory<byte>.Empty
2050 Записывает в Current значение field
```

<a id="sym-16467"></a>

## CbFieldIterator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2058 · method

```
CbFieldIterator(ReadOnlyMemory<byte> data, CbFieldType uniformType)
```

Границы Ctags · строки 2058–2064

```
2060 Записывает в _nextData значение data
2061 Записывает в _uniformType значение uniformType
2063 Вызывает MoveNext()
```

<a id="sym-16468"></a>

## CbFieldIterator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2070 · method

```
CbFieldIterator(CbFieldIterator other)
```

Границы Ctags · строки 2070–2075

```
2072 Записывает в _nextData значение other._nextData
2073 Записывает в _uniformType значение other._uniformType
2074 Записывает в Current значение other.Current
```

<a id="sym-16469"></a>

## MakeSingle

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2082 · method

```
MakeSingle(CbField field)
```

AST · строки 2082–2085

```
2084 Возвращает new CbFieldIterator(field)
```

<a id="sym-16470"></a>

## MakeRange

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2093 · method

```
MakeRange(ReadOnlyMemory<byte> view, CbFieldType type = CbFieldType.HasFieldType)
```

AST · строки 2093–2096

```
2095 Возвращает new CbFieldIterator(view, type)
```

<a id="sym-16471"></a>

## IsValid

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2102 · method

```
IsValid()
```

AST · строки 2102–2105

```
2104 Возвращает Current.GetType() != CbFieldType.None
```

<a id="sym-16472"></a>

## GetCurrent

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2111 · method

```
GetCurrent()
```

AST · строки 2111–2114

```
2113 Возвращает Current
```

<a id="sym-16473"></a>

## IterateRangeAttachments

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2120 · method

```
IterateRangeAttachments(Action<CbField> visitor)
```

AST · строки 2120–2144

```
2123 Если CbFieldUtils.HasFieldType(Current.GetTypeWithFlags())
2125   Цикл — for (CbFieldIterator it = new(this); it; ++it)
2127     Если CbFieldUtils.MayContainAttachments(it.Current.GetTypeWithFlags())
2129       Вызывает it.Current.IterateAttachments(visitor)
2135 Иначе
2136   Если CbFieldUtils.MayContainAttachments(Current.GetTypeWithFlags())
2138     Цикл — for (CbFieldIterator it = new(this); it; ++it)
2140       Вызывает it.Current.IterateAttachments(visitor)
```

<a id="sym-16474"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2150 · method

```
MoveNext()
```

AST · строки 2150–2163

```
2152 Если _nextData.Length > 0
2154   Записывает в Current значение new CbField(_nextData, _uniformType)
2155   Записывает в _nextData значение _nextData.Slice(Current.Memory.Length)
2156   Возвращает true
2159 Иначе
2160   Записывает в Current значение CbField.Empty
2161   Возвращает false
```

<a id="sym-16475"></a>

## operator bool

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2169 · method

```
operator bool(CbFieldIterator iterator)
```

Границы Ctags · строки 2169–2172

```
2171 Возвращает iterator.IsValid()
```

<a id="sym-16476"></a>

## operator ++

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2179 · method

```
operator ++(CbFieldIterator iterator)
```

Границы Ctags · строки 2179–2182

```
2181 Возвращает new CbFieldIterator(iterator._nextData, iterator._uniformType)
```

<a id="sym-16477"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2191 · method

```
GetHashCode()
```

AST · строки 2191–2194

```
2193 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16478"></a>

## operator ==

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2197 · method

```
operator ==(CbFieldIterator a, CbFieldIterator b)
```

Границы Ctags · строки 2197–2200

```
2199 Возвращает a.Current.Equals(b.Current)
```

<a id="sym-16479"></a>

## operator !=

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2203 · method

```
operator !=(CbFieldIterator a, CbFieldIterator b)
```

Границы Ctags · строки 2203–2206

```
2205 Возвращает !a.Current.Equals(b.Current)
```

<a id="sym-16480"></a>

## CbArrayDebugView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2212 · method

```
CbArrayDebugView(CbArray array)
```

Границы Ctags · строки 2212–2216

```
2215 Результат выражения — [.. array.Select(x => x.Value)]
```

<a id="sym-16481"></a>

## CbArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2241 · method

```
CbArray()
```

Границы Ctags · строки 2241–2244

```
2243 Записывает в _innerField значение Empty._innerField
```

<a id="sym-16482"></a>

## CbArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2250 · method

```
CbArray(CbField field)
```

Границы Ctags · строки 2250–2253

```
2252 Записывает в _innerField значение field
```

<a id="sym-16483"></a>

## CbArray

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2260 · method

```
CbArray(ReadOnlyMemory<byte> data, CbFieldType type = CbFieldType.HasFieldType)
```

Границы Ctags · строки 2260–2263

```
2262 Записывает в _innerField значение new CbField(data, type)
```

<a id="sym-16484"></a>

## AsField

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2282 · method

```
AsField()
```

AST · строки 2282–2282

```
2282 Результат выражения — _innerField
```

<a id="sym-16485"></a>

## GetSize

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2295 · method

```
GetSize()
```

AST · строки 2295–2298

```
2297 Возвращает (int)Math.Min((ulong)sizeof(CbFieldType) + _innerField.GetPayloadSize(), Int32.MaxValue)
```

<a id="sym-16486"></a>

## GetHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2304 · method

```
GetHash()
```

AST · строки 2304–2315

```
2306 Область использования — using (Blake3.Hasher hasher = Blake3.Hasher.New())
2308   Вызывает AppendHash(hasher)
2310   Объявляет — byte[] result = new byte[Blake3Hash.NumBytes];
2311   Вызывает hasher.Finalize(result)
2313   Возвращает new Blake3Hash(result)
```

<a id="sym-16487"></a>

## AppendHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2320 · method

```
AppendHash(Blake3.Hasher hasher)
```

AST · строки 2320–2325

```
2322 Объявляет — byte[] serializedType = [(byte)_innerField.GetType()];
2323 Вызывает hasher.Update(serializedType)
2324 Вызывает hasher.Update(_innerField.Payload.Span)
```

<a id="sym-16488"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2331 · method

```
GetHashCode()
```

AST · строки 2331–2331

```
2331 Результат выражения — BinaryPrimitives.ReadInt32BigEndian(GetHash().Span)
```

<a id="sym-16489"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2353 · method

```
CopyTo(Span<byte> buffer)
```

AST · строки 2353–2357

```
2355 Записывает в buffer[0] значение (byte)GetType()
2356 Вызывает GetPayloadView().Span.CopyTo(buffer.Slice(1))
```

<a id="sym-16490"></a>

## TryGetView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2368 · method

```
TryGetView(out ReadOnlyMemory<byte> outView)
```

AST · строки 2368–2376

```
2370 Если _innerField.HasName()
2372   Записывает в outView значение ReadOnlyMemory<byte>.Empty
2373   Возвращает false
2375 Возвращает _innerField.TryGetView(out outView)
```

<a id="sym-16491"></a>

## CreateIterator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2379 · method

```
CreateIterator()
```

AST · строки 2379–2379

```
2379 Результат выражения — _innerField.CreateIterator()
```

<a id="sym-16492"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2382 · method

```
GetEnumerator()
```

AST · строки 2382–2382

```
2382 Результат выражения — _innerField.GetEnumerator()
```

<a id="sym-16493"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2385 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16494"></a>

## GetType

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2390 · method

```
GetType()
```

AST · строки 2390–2390

```
2390 Результат выражения — _innerField.GetType()
```

<a id="sym-16495"></a>

## GetPayloadView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2393 · method

```
GetPayloadView()
```

AST · строки 2393–2393

```
2393 Результат выражения — _innerField.GetPayloadView()
```

<a id="sym-16496"></a>

## CbObjectDebugView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2401 · method

```
CbObjectDebugView(CbObject obj)
```

Границы Ctags с фрагментами · строки 2401–2412

```
2403 Вложенное определение — [DebuggerDisplay("{Name}: {Value}")]
```

<a id="sym-16497"></a>

## CbObject

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2440 · method

```
CbObject(CbField field)
```

Границы Ctags · строки 2440–2443

```
2442 Записывает в _innerField значение new CbField(field.Memory, field.TypeWithFlags)
```

<a id="sym-16498"></a>

## CbObject

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2450 · method

```
CbObject(ReadOnlyMemory<byte> buffer, CbFieldType fieldType = CbFieldType.HasFieldType)
```

Границы Ctags · строки 2450–2453

```
2452 Записывает в _innerField значение new CbField(buffer, fieldType)
```

<a id="sym-16499"></a>

## Build

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2460 · method

```
Build(Action<CbWriter> build)
```

AST · строки 2460–2467

```
2462 Объявляет — CbWriter writer = new();
2463 Вызывает writer.BeginObject()
2464 Вызывает build(writer)
2465 Вызывает writer.EndObject()
2466 Возвращает new CbObject(writer.ToByteArray())
```

<a id="sym-16500"></a>

## AsField

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2499 · method

```
AsField()
```

AST · строки 2499–2499

```
2499 Результат выражения — _innerField
```

<a id="sym-16501"></a>

## GetSize

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2512 · method

```
GetSize()
```

AST · строки 2512–2515

```
2514 Возвращает sizeof(CbFieldType) + _innerField.Payload.Length
```

<a id="sym-16502"></a>

## GetHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2521 · method

```
GetHash()
```

AST · строки 2521–2532

```
2523 Область использования — using (Blake3.Hasher hasher = Blake3.Hasher.New())
2525   Вызывает AppendHash(hasher)
2527   Объявляет — byte[] data = new byte[Blake3Hash.NumBytes];
2528   Вызывает hasher.Finalize(data)
2530   Возвращает new Blake3Hash(data)
```

<a id="sym-16503"></a>

## AppendHash

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2538 · method

```
AppendHash(Blake3.Hasher hasher)
```

AST · строки 2538–2543

```
2540 Объявляет — byte[] temp = [(byte)_innerField.GetType()];
2541 Вызывает hasher.Update(temp)
2542 Вызывает hasher.Update(_innerField.Payload.Span)
```

<a id="sym-16504"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2549 · method

```
GetHashCode()
```

AST · строки 2549–2549

```
2549 Результат выражения — BinaryPrimitives.ReadInt32BigEndian(GetHash().Span)
```

<a id="sym-16505"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2571 · method

```
CopyTo(Span<byte> buffer)
```

AST · строки 2571–2575

```
2573 Записывает в buffer[0] значение (byte)_innerField.GetType()
2574 Вызывает _innerField.Payload.Span.CopyTo(buffer.Slice(1))
```

<a id="sym-16506"></a>

## GetView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2587 · method

```
GetView()
```

AST · строки 2587–2597

```
2589 Объявляет — ReadOnlyMemory<byte> memory;
2590 Если !TryGetView(out memory)
2592   Объявляет — byte[] data = new byte[GetSize()];
2593   Вызывает CopyTo(data)
2594   Записывает в memory значение data
2596 Возвращает memory
```

<a id="sym-16507"></a>

## TryGetView

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2607 · method

```
TryGetView(out ReadOnlyMemory<byte> outView)
```

AST · строки 2607–2615

```
2609 Если _innerField.HasName()
2611   Записывает в outView значение ReadOnlyMemory<byte>.Empty
2612   Возвращает false
2614 Возвращает _innerField.TryGetView(out outView)
```

<a id="sym-16508"></a>

## CreateIterator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2618 · method

```
CreateIterator()
```

AST · строки 2618–2618

```
2618 Результат выражения — _innerField.CreateIterator()
```

<a id="sym-16509"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2621 · method

```
GetEnumerator()
```

AST · строки 2621–2621

```
2621 Результат выражения — _innerField.GetEnumerator()
```

<a id="sym-16510"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2624 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-16511"></a>

## ToJson

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2638 · method

```
ToJson()
```

AST · строки 2638–2646

```
2640 Объявляет — ArrayBufferWriter<byte> buffer = new();
2641 Область использования — using (Utf8JsonWriter jsonWriter = new(buffer))
2643   Вызывает ToJson(jsonWriter, JsonSerializerOptions.Default)
2645 Возвращает Encoding.UTF8.GetString(buffer.WrittenMemory.Span)
```

<a id="sym-16512"></a>

## ToJson

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2652 · method

```
ToJson(Utf8JsonWriter writer)
```

AST · строки 2652–2660

```
2654 Вызывает writer.WriteStartObject()
2655 Перебор — foreach (CbField field in _innerField)
2657   Вызывает CbFieldJsonConverter.WriteField(writer, field, JsonSerializerOptions.Default)
2659 Вызывает writer.WriteEndObject()
```

<a id="sym-16513"></a>

## ToJson

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2667 · method

```
ToJson(Utf8JsonWriter writer, JsonSerializerOptions options)
```

AST · строки 2667–2675

```
2669 Вызывает writer.WriteStartObject()
2670 Перебор — foreach (CbField field in _innerField)
2672   Вызывает CbFieldJsonConverter.WriteField(writer, field, options)
2674 Вызывает writer.WriteEndObject()
```

<a id="sym-16514"></a>

## FromJson

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2681 · method

```
FromJson(string json)
```

AST · строки 2681–2684

```
2683 Возвращает CbJsonReader.FromJson(json)
```

<a id="sym-16515"></a>

## CbObjectId

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2698 · method

```
CbObjectId(uint a, uint b, uint c)
```

AST · строки 2698–2859

```
2717 Инициализирует — : this(BinaryPrimitives.ReadUInt32BigEndian(payload[0..4]), BinaryPrimitives.ReadUInt32BigEndian(payload[4..8]), BinaryPrimitives.ReadUInt32BigEndian(payload[8..12]))
2718 Пустое тело функции.
```

<a id="sym-16516"></a>

## Compare

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2869 · method

```
Compare(CbObjectId x, CbObjectId y)
```

AST · строки 2869–2872

```
2871 Возвращает y.CompareTo(x)
```

<a id="sym-16517"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2881 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 2881–2881

```
2881 Результат выражения — CbObjectId.Parse(reader.GetString()!)
```

<a id="sym-16518"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbField.cs, строка 2884 · method

```
Write(Utf8JsonWriter writer, CbObjectId value, JsonSerializerOptions options)
```

AST · строки 2884–2884

```
2884 Результат выражения — writer.WriteStringValue(value.ToString())
```

<a id="sym-16519"></a>

## CbPackageHeader

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 26 · method

```
CbPackageHeader(uint attachmentCount, uint reserved1 = 0, uint reserved2 = 0)
```

Границы Ctags · строки 26–33

```
28 Записывает в HeaderMagic значение CbPackageConstants.CbPackageHeaderMagic
29 Записывает в AttachmentCount значение attachmentCount
31 Записывает в Reserved1 значение reserved1
32 Записывает в Reserved2 значение reserved2
```

<a id="sym-16520"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 45 · method

```
ReadAsync(Stream s)
```

AST · строки 45–68

```
48 Объявляет — byte[] buf = new byte[Length];
49 Объявляет — int readBytes = await s.ReadAsync(buf, 0, Length);
50 Если readBytes != Length
52   Выбрасывает исключение — throw new Exception($"Was not able to read package header, not enough bytes. Bytes read: {readBytes}");
55 Объявляет — using MemoryStream ms = new(buf);
56 Объявляет — using BinaryReader reader = new(ms);
57 Объявляет — uint headerMagic = reader.ReadUInt32();
58 Если headerMagic != CbPackageConstants.CbPackageHeaderMagic
60   Выбрасывает исключение — throw new Exception($"Magic did not match, expected {CbPackageConstants.CbPackageHeaderMagic} got {headerMagic}");
63 Объявляет — uint attachmentCount = reader.ReadUInt32();
64 Объявляет — uint reserved1 = reader.ReadUInt32();
65 Объявляет — uint reserved2 = reader.ReadUInt32();
67 Возвращает new CbPackageHeader(attachmentCount, reserved1, reserved2)
```

<a id="sym-16521"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 70 · method

```
Write(Stream stream)
```

AST · строки 70–77

```
72 Объявляет — using BinaryWriter writer = new(stream, Encoding.ASCII, leaveOpen: true);
73 Вызывает writer.Write(HeaderMagic)
74 Вызывает writer.Write(AttachmentCount)
75 Вызывает writer.Write(Reserved1)
76 Вызывает writer.Write(Reserved2)
```

<a id="sym-16522"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 127 · method

```
ReadAsync(Stream s)
```

AST · строки 127–148

```
129 Объявляет — byte[] buf = new byte[Length];
130 Объявляет — int readBytes = await s.ReadAsync(buf, 0, Length);
131 Если readBytes != Length
133   Выбрасывает исключение — throw new Exception($"Was not able to read package attachment entry, not enough bytes. Bytes read: {readBytes}");
135 Объявляет — using MemoryStream ms = new(buf);
136 Объявляет — using BinaryReader reader = new(ms);
137 Объявляет — ulong payloadSize = reader.ReadUInt64();
139 Объявляет — uint flags = reader.ReadUInt32();
140 Объявляет — byte[] hashBytes = reader.ReadBytes(20);
142 Возвращает new CbPackageAttachmentEntry { PayloadSize = payloadSize, Flags = (CbPackageAttachmentFlags)flags, AttachmentHash = new IoHash(hashBytes), }
```

<a id="sym-16523"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 156 · method

```
Write(Stream stream)
```

AST · строки 156–162

```
158 Объявляет — using BinaryWriter writer = new(stream, Encoding.ASCII, leaveOpen: true);
159 Вызывает writer.Write(PayloadSize)
160 Вызывает writer.Write((uint)Flags)
161 Вызывает writer.Write(AttachmentHash.ToByteArray())
```

<a id="sym-16524"></a>

## CbPackageReader

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 176 · method

```
CbPackageReader(CbPackageHeader header, CbObject rootObject, IoHash rootHash, List<CbPackageAttachmentEntry> attachmentEntries, Stream attachmentsStream)
```

Границы Ctags · строки 176–183

```
178 Записывает в _header значение header
179 Записывает в _attachmentEntries значение attachmentEntries
180 Записывает в _attachmentsStream значение attachmentsStream
181 Записывает в RootObject значение rootObject
182 Записывает в RootHash значение rootHash
```

<a id="sym-16525"></a>

## ReadStreamAsync

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 185 · method

```
ReadStreamAsync(Stream s, int count)
```

AST · строки 185–202

```
187 Объявляет — int index = 0;
188 Объявляет — byte[] bytes = new byte[count];
189 Тело цикла — do
191   Объявляет — int n = await s.ReadAsync(new Memory<byte>(bytes, index, count - index)) .ConfigureAwait(false);
193   Если n == 0
195     Выбрасывает исключение — throw new Exception("Unexpected end of stream");
198   Обновляет index операцией += с n
189 Условие продолжения — index < count
201 Возвращает bytes
```

<a id="sym-16526"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 209 · method

```
CreateAsync(Stream s)
```

AST · строки 209–252

```
211 Объявляет — CbPackageHeader header = await CbPackageHeader.ReadAsync(s);
213 Объявляет — List<CbPackageAttachmentEntry> entries = [];
215 Объявляет — uint attachmentsCount = header.AttachmentCount + 1;
217 Цикл — for (int i = 0; i < attachmentsCount; i++)
219   Объявляет — CbPackageAttachmentEntry entry = await CbPackageAttachmentEntry.ReadAsync(s);
220   Вызывает entries.Add(entry)
223 Если entries.Count < 1
225   Выбрасывает исключение — throw new Exception("Did not find any root object entry when reading CbPackage");
229 Объявляет — CbPackageAttachmentEntry rootObject = entries.First();
230 Вызывает entries.RemoveAt(0)
231 Если !rootObject.Flags.HasFlag(CbPackageAttachmentFlags.IsObject)
233   Выбрасывает исключение — throw new Exception("First attachment must be a CbObject for a package");
235 Если rootObject.Flags.HasFlag(CbPackageAttachmentFlags.IsError)
237   Выбрасывает исключение — throw new Exception("First attachment was a error object");
239 Если rootObject.Flags.HasFlag(CbPackageAttachmentFlags.IsCompressed)
242   Выбрасывает исключение — throw new Exception("First attachment must not be compressed");
245 Если rootObject.PayloadSize > Int32.MaxValue
247   Выбрасывает исключение — throw new Exception($"Package attachments larger then {Int32.MaxValue} not supported");
249 Объявляет — byte[] rootObjectBytes = await ReadStreamAsync(s, (int)rootObject.PayloadSize);
251 Возвращает new CbPackageReader(header, new CbObject(rootObjectBytes), rootObject.AttachmentHash, entries, s)
```

<a id="sym-16527"></a>

## IterateAttachmentsAsync

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 258 · method

```
IterateAttachmentsAsync()
```

AST · строки 258–272

```
261 Объявляет — await using Stream s = _attachmentsStream;
263 Перебор — foreach (CbPackageAttachmentEntry entry in _attachmentEntries)
265   Если entry.PayloadSize > Int32.MaxValue
267     Выбрасывает исключение — throw new Exception($"Package attachments larger then {Int32.MaxValue} not supported");
269   Объявляет — byte[] blob = await ReadStreamAsync(s, (int)entry.PayloadSize);
270   Передаёт управление итератору — yield return (entry, blob);
```

<a id="sym-16528"></a>

## CbPackageBuilder

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 295 · method

```
CbPackageBuilder()
```

Границы Ctags · строки 295–297

```
296 Пустое тело функции.
```

<a id="sym-16529"></a>

## Dispose

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 300 · method

```
Dispose()
```

AST · строки 300–306

```
302 Перебор — foreach ((CbPackageAttachmentEntry _, Stream stream) in _streamAttachments)
304   Вызывает stream.Dispose()
```

<a id="sym-16530"></a>

## AddAttachment

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 315 · method

```
AddAttachment(IoHash attachmentHash, CbPackageAttachmentFlags flags, byte[] blobMemory)
```

AST · строки 315–325

```
317 Объявляет — CbPackageAttachmentEntry entry = new() { AttachmentHash = attachmentHash, Flags = flags, PayloadSize = (ulong)blobMemory.LongLength };
324 Вызывает _streamAttachments.Add((entry, new MemoryStream(blobMemory)))
```

<a id="sym-16531"></a>

## AddAttachment

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 335 · method

```
AddAttachment(IoHash attachmentHash, CbPackageAttachmentFlags flags, Stream stream, ulong length)
```

AST · строки 335–345

```
337 Объявляет — CbPackageAttachmentEntry entry = new() { AttachmentHash = attachmentHash, Flags = flags, PayloadSize = length };
344 Вызывает _streamAttachments.Add((entry, stream))
```

<a id="sym-16532"></a>

## ToByteArrayAsync

Source/Programs/Shared/EpicGames.Serialization/CbPackage.cs, строка 351 · method

```
ToByteArrayAsync()
```

AST · строки 351–380

```
353 Объявляет — MemoryStream packageBuffer = new();
355 Если _streamAttachments.Count == 0
357   Выбрасывает исключение — throw new Exception("Expected the first attachment to be a CbObject but found no attachment");
361 Объявляет — CbPackageHeader header = new() { HeaderMagic = CbPackageConstants.CbPackageHeaderMagic, AttachmentCount = (uint)_streamAttachments.Count - 1, // the root object does not count as a attachment Reserved1 = 0, Reserved2 = 0, };
369 Вызывает header.Write(packageBuffer)
370 Перебор — foreach ((CbPackageAttachmentEntry entry, Stream _) in _streamAttachments)
372   Вызывает entry.Write(packageBuffer)
375 Перебор — foreach ((CbPackageAttachmentEntry _, Stream stream) in _streamAttachments)
377   Операция — await stream.CopyToAsync(packageBuffer)
379 Возвращает packageBuffer.ToArray()
```

<a id="sym-16533"></a>

## CbFieldAttribute

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 32 · method

```
CbFieldAttribute()
```

Границы Ctags · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-16534"></a>

## CbFieldAttribute

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 40 · method

```
CbFieldAttribute(string name)
```

Границы Ctags · строки 40–43

```
42 Записывает в Name значение name
```

<a id="sym-16535"></a>

## CbDiscriminatorAttribute

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 67 · method

```
CbDiscriminatorAttribute(string name)
```

Явное объявление · строки 67–67

```
67 Первичный конструктор типа CbDiscriminatorAttribute. При создании экземпляра передаются параметры (string name). Вид объявления — class_declaration.
```

<a id="sym-16536"></a>

## CbException

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 81 · method

```
CbException(string message)
```

Границы Ctags · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-16537"></a>

## CbException

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 86 · method

```
CbException(string message, Exception inner)
```

Границы Ctags · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-16538"></a>

## CbEmptyClassException

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 97 · method

```
CbEmptyClassException(Type classType)
```

Комментарий исходника

```
<summary>
Exception indicating that a class does not have any fields to serialize
</summary>
<remarks>
Constructor
</remarks>
```

<a id="sym-16539"></a>

## Serialize

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 116 · method

```
Serialize(Type type, object value)
```

AST · строки 116–121

```
118 Объявляет — CbWriter writer = new();
119 Вызывает CbConverter.GetConverter(type).WriteObject(writer, value)
120 Возвращает writer.ToObject()
```

<a id="sym-16540"></a>

## Serialize

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 129 · method

```
Serialize(T value)
```

AST · строки 129–134

```
131 Объявляет — CbWriter writer = new();
132 Вызывает CbConverter.GetConverter<T>().Write(writer, value)
133 Возвращает writer.ToObject()
```

<a id="sym-16541"></a>

## SerializeToByteArray

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 142 · method

```
SerializeToByteArray(T value)
```

AST · строки 142–147

```
144 Объявляет — CbWriter writer = new();
145 Вызывает CbConverter.GetConverter<T>().Write(writer, value)
146 Возвращает writer.ToByteArray()
```

<a id="sym-16542"></a>

## Serialize

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 155 · method

```
Serialize(CbWriter writer, T value)
```

AST · строки 155–158

```
157 Вызывает CbConverter.GetConverter<T>().Write(writer, value)
```

<a id="sym-16543"></a>

## Serialize

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 167 · method

```
Serialize(CbWriter writer, CbFieldName name, T value)
```

AST · строки 167–170

```
169 Вызывает CbConverter.GetConverter<T>().WriteNamed(writer, name, value)
```

<a id="sym-16544"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 178 · method

```
Deserialize(CbField field, Type type)
```

AST · строки 178–181

```
180 Возвращает CbConverter.GetConverter(type).ReadObject(field)
```

<a id="sym-16545"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 189 · method

```
Deserialize(CbField field)
```

AST · строки 189–192

```
191 Возвращает CbConverter.GetConverter<T>().Read(field)
```

<a id="sym-16546"></a>

## FromJson

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 220 · method

```
FromJson(string json)
```

AST · строки 220–227

```
222 Объявляет — using JsonDocument document = JsonDocument.Parse(json);
223 Объявляет — CbWriter writer = new();
224 Вызывает ReadJsonField(document.RootElement, null, writer)
226 Возвращает writer.ToObject()
```

<a id="sym-16547"></a>

## ReadJsonField

Source/Programs/Shared/EpicGames.Serialization/CbSerializer.cs, строка 229 · method

```
ReadJsonField(JsonElement jsonElement, string? fieldName, CbWriter writer)
```

AST · строки 229–406

```
231 Выбор ветви — switch (jsonElement.ValueKind)
232   Операция — { case JsonValueKind.Object: { if (String.IsNullOrEmpty(fieldName)) { writer.BeginObject(); } else { writer.BeginObject(fieldName); } foreach (JsonProperty prop in jsonElement.EnumerateObject()) { ReadJsonField(prop.Value, prop.Name, writer); } writer.EndObject(); break; } case JsonValueKind.Array: { if (String.IsNullOrEmpty(fieldName)) { writer.BeginArray(); } else { writer.BeginArray(fieldName); } foreach (JsonElement prop in jsonElement.EnumerateArray()) { ReadJsonField(prop, null, writer); } writer.EndArray(); break; } case JsonValueKind.Null: { if (String.IsNullOrEmpty(fieldName)) { writer.WriteNullValue(); } else { writer.WriteNull(fieldName); } break; } case JsonValueKind.True: { if (String.IsNullOrEmpty(fieldName)) { writer.WriteBoolValue(true); } else { writer.WriteBool(fieldName, true); } break; } case JsonValueKind.False: { if (String.IsNullOrEmpty(fieldName)) { writer.WriteBoolValue(false); } else { writer.WriteBool(fieldName, false); } break; } case JsonValueKind.Number: { if (String.IsNullOrEmpty(fieldName)) { writer.WriteDoubleValue(jsonElement.GetDouble()); } else { writer.WriteDouble(fieldName, jsonElement.GetDouble()); } break; } case JsonValueKind.String: { string? value = jsonElement.GetString() ?? ""; if (CbObjectId.TryParse(value, out CbObjectId oid)) { if (String.IsNullOrEmpty(fieldName)) { writer.WriteObjectIdValue(oid); } else { writer.WriteObjectId(fieldName, oid); } return; } { if (IoHash.TryParse(value, out IoHash hash)) { if (String.IsNullOrEmpty(fieldName)) { writer.WriteHashValue(hash); } else { writer.WriteHash(fieldName, hash); } return; } } int pos = value.IndexOf(BinaryAttachmentPrefix, StringComparison.OrdinalIgnoreCase); if (pos != -1) { value = value.Substring(pos); if (IoHash.TryParse(value, out IoHash hash)) { if (String.IsNullOrEmpty(fieldName)) { writer.WriteBinaryAttachmentValue(hash); } else { writer.WriteBinaryAttachment(fieldName, hash); } return; } } pos = value.IndexOf(CompactBinaryAttachmentPrefix, StringComparison.OrdinalIgnoreCase); if (pos != -1) { value = value.Substring(pos); if (IoHash.TryParse(value, out IoHash hash)) { if (String.IsNullOrEmpty(fieldName)) { writer.WriteObjectAttachmentValue(hash); } else { writer.WriteObjectAttachment(fieldName, hash); } return; } } if (String.IsNullOrEmpty(fieldName)) { writer.WriteStringValue(value); } else { writer.WriteString(fieldName, value); } break; } case JsonValueKind.Undefined: break; default: throw new NotImplementedException(); }
```

<a id="sym-16548"></a>

## CbWriterException

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 22 · method

```
CbWriterException(string message)
```

Границы Ctags · строки 22–25

```
24 Пустое тело функции.
```

<a id="sym-16549"></a>

## CbWriterException

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 32 · method

```
CbWriterException(string message, Exception? ex)
```

Границы Ctags · строки 32–35

```
34 Пустое тело функции.
```

<a id="sym-16550"></a>

## BeginObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 47 · method

```
BeginObject(CbFieldName name)
```

Комментарий исходника

```
<summary>
Begin writing an object field
</summary>
<param name="name">Name of the field. May be empty for fields that are not part of another object.</param>
```

<a id="sym-16551"></a>

## EndObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 52 · method

```
EndObject()
```

Комментарий исходника

```
<summary>
End the current object
</summary>
```

<a id="sym-16552"></a>

## BeginArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 59 · method

```
BeginArray(CbFieldName name, CbFieldType elementType)
```

Комментарий исходника

```
<summary>
Begin writing a named array field
</summary>
<param name="name">Name of the field, or an empty string.</param>
<param name="elementType">Type of the field. May be <see cref="CbFieldType.None"/> for non-uniform arrays.</param>
```

<a id="sym-16553"></a>

## EndArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 64 · method

```
EndArray()
```

Комментарий исходника

```
<summary>
End the current array
</summary>
```

<a id="sym-16554"></a>

## WriteField

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 72 · method

```
WriteField(CbFieldType type, CbFieldName name, int length)
```

Комментарий исходника

```
<summary>
Writes the header for a named field
</summary>
<param name="type">Type of the field</param>
<param name="name">Name of the field. May be empty for fields that are not part of another object.</param>
<param name="length">Length of data for the field</param>
```

<a id="sym-16555"></a>

## WriteReference

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 78 · method

```
WriteReference(ReadOnlyMemory<byte> data)
```

Комментарий исходника

```
<summary>
Writes a reference to an external binary field into the output stream
</summary>
<param name="data">Data to reference</param>
```

<a id="sym-16556"></a>

## CbFieldName

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 84 · method

```
CbFieldName(Utf8String Text)
```

Границы Ctags с фрагментами · строки 84–95

```
89 Вложенное определение — public static implicit operator CbFieldName(string text) => new(new Utf8String(text));
94 Вложенное определение — public static implicit operator CbFieldName(Utf8String text) => new(text);
```

<a id="sym-16557"></a>

## Reset

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 119 · method

```
Reset()
```

AST · строки 119–131

```
121 Записывает в _fieldType значение CbFieldType.None
122 Записывает в _writeFieldType значение true
123 Записывает в _uniformFieldType значение CbFieldType.None
124 Записывает в _name значение default
125 Записывает в _itemCount значение 0
126 Записывает в _data значение default
127 Записывает в _length значение 0
128 Записывает в _firstChild значение null
129 Записывает в _lastChild значение null
130 Записывает в _nextSibling значение null
```

<a id="sym-16558"></a>

## AddChild

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 133 · method

```
AddChild(Scope child)
```

AST · строки 133–144

```
135 Если _lastChild == null
137   Записывает в _firstChild значение child
140 Иначе
141   Записывает в _lastChild._nextSibling значение child
143 Записывает в _lastChild значение child
```

<a id="sym-16559"></a>

## CbWriterBase

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 158 · method

```
CbWriterBase()
```

Границы Ctags · строки 158–161

```
160 Вызывает _openScopes.Push(_rootScope)
```

<a id="sym-16560"></a>

## Reset

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 166 · method

```
Reset()
```

AST · строки 166–170

```
168 Вызывает AddChildrenToFreeList(_rootScope)
169 Вызывает _rootScope.Reset()
```

<a id="sym-16561"></a>

## AddChildrenToFreeList

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 172 · method

```
AddChildrenToFreeList(Scope root)
```

AST · строки 172–180

```
174 Цикл — for (Scope? child = root._firstChild; child != null; child = child._nextSibling)
176   Вызывает AddChildrenToFreeList(child)
177   Вызывает child.Reset()
178   Вызывает _freeScopes.Push(child)
```

<a id="sym-16562"></a>

## AllocScope

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 186 · method

```
AllocScope()
```

AST · строки 186–194

```
188 Объявляет — Scope? scope;
189 Если !_freeScopes.TryPop(out scope)
191   Записывает в scope значение new Scope()
193 Возвращает scope
```

<a id="sym-16563"></a>

## AddLeafData

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 200 · method

```
AddLeafData(ReadOnlyMemory<byte> data)
```

AST · строки 200–208

```
202 Объявляет — Scope scope = AllocScope();
203 Записывает в scope._data значение data
204 Записывает в scope._length значение data.Length
206 Объявляет — Scope currentScope = _openScopes.Peek();
207 Вызывает currentScope.AddChild(scope)
```

<a id="sym-16564"></a>

## EnterScope

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 213 · method

```
EnterScope(CbFieldType fieldType, CbFieldName name)
```

AST · строки 213–226

```
215 Объявляет — Scope currentScope = _openScopes.Peek();
217 Объявляет — Scope scope = AllocScope();
218 Записывает в scope._fieldType значение fieldType
219 Записывает в scope._writeFieldType значение currentScope._uniformFieldType == CbFieldType.None
220 Записывает в scope._name значение name.Text
222 Вызывает currentScope.AddChild(scope)
224 Вызывает _openScopes.Push(scope)
225 Возвращает scope
```

<a id="sym-16565"></a>

## LeaveScope

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 231 · method

```
LeaveScope()
```

AST · строки 231–320

```
233 Вызывает WriteFields()
234 Объявляет — Scope scope = _openScopes.Peek();
237 Объявляет — int childrenLength = 0;
238 Цикл — for (Scope? child = scope._firstChild; child != null; child = child._nextSibling)
240   Обновляет childrenLength операцией += с child._length
244 Если scope._fieldType != CbFieldType.None
247   Объявляет — int headerLength = 0;
248   Если scope._writeFieldType
250     Операция — headerLength++
251     Если !scope._name.IsEmpty
253       Обновляет headerLength операцией += с VarInt.MeasureUnsigned(scope._name.Length) + scope._name.Length
258   Объявляет — int payloadLength = 0;
259   Если CbFieldUtils.IsArray(scope._fieldType)
261     Обновляет payloadLength операцией += с VarInt.MeasureUnsigned(scope._itemCount)
263   Если scope._fieldType == CbFieldType.UniformObject || scope._fieldType == CbFieldType.UniformArray
265     Операция — payloadLength++
269   Объявляет — int payloadLengthBytes = VarInt.MeasureUnsigned(payloadLength + childrenLength);
272   Объявляет — Memory<byte> header = Allocate(headerLength + payloadLengthBytes + payloadLength);
273   Записывает в scope._data значение header
274   Записывает в _bufferPos значение _bufferEnd
277   Объявляет — Span<byte> span = header.Span;
278   Если scope._writeFieldType
280     Если scope._name.IsEmpty
282       Записывает в span[0] значение (byte)scope._fieldType
283       Записывает в span значение span.Slice(1)
286     Иначе
287       Записывает в span[0] значение (byte)(scope._fieldType | CbFieldType.HasFieldName)
288       Записывает в span значение span.Slice(1)
290       Объявляет — int bytesWritten = VarInt.WriteUnsigned(span, scope._name.Length);
291       Записывает в span значение span.Slice(bytesWritten)
293       Вызывает scope._name.Span.CopyTo(span)
294       Записывает в span значение span.Slice(scope._name.Length)
298   Вызывает VarInt.WriteUnsigned(span, payloadLength + childrenLength)
299   Записывает в span значение span.Slice(payloadLengthBytes)
301   Если CbFieldUtils.IsArray(scope._fieldType)
303     Объявляет — int itemCountBytes = VarInt.WriteUnsigned(span, scope._itemCount);
304     Записывает в span значение span.Slice(itemCountBytes)
308   Если scope._fieldType == CbFieldType.UniformObject || scope._fieldType == CbFieldType.UniformArray
310     Записывает в span[0] значение (byte)scope._uniformFieldType
311     Записывает в span значение span.Slice(1)
314   Вызывает Debug.Assert(span.Length == 0)
318 Записывает в scope._length значение childrenLength + scope._data.Length
319 Вызывает _openScopes.Pop()
```

<a id="sym-16566"></a>

## BeginObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 326 · method

```
BeginObject(CbFieldName name)
```

AST · строки 326–334

```
328 Вызывает WriteFields()
330 Объявляет — Scope parentScope = _openScopes.Peek();
331 Операция — parentScope._itemCount++
333 Вызывает EnterScope(CbFieldType.Object, name)
```

<a id="sym-16567"></a>

## BeginUniformObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 341 · method

```
BeginUniformObject(CbFieldName name, CbFieldType elementType)
```

AST · строки 341–350

```
343 Вызывает WriteFields()
345 Объявляет — Scope parentScope = _openScopes.Peek();
346 Операция — parentScope._itemCount++
348 Объявляет — Scope scope = EnterScope(CbFieldType.UniformObject, name);
349 Записывает в scope._uniformFieldType значение elementType
```

<a id="sym-16568"></a>

## EndObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 355 · method

```
EndObject()
```

AST · строки 355–355

```
355 Результат выражения — LeaveScope()
```

<a id="sym-16569"></a>

## BeginArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 362 · method

```
BeginArray(CbFieldName name, CbFieldType elementType)
```

AST · строки 362–371

```
364 Вызывает WriteFields()
366 Объявляет — Scope parentScope = _openScopes.Peek();
367 Операция — parentScope._itemCount++
369 Объявляет — Scope scope = EnterScope((elementType == CbFieldType.None) ? CbFieldType.Array : CbFieldType.UniformArray, name);
370 Записывает в scope._uniformFieldType значение elementType
```

<a id="sym-16570"></a>

## EndArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 376 · method

```
EndArray()
```

AST · строки 376–376

```
376 Результат выражения — LeaveScope()
```

<a id="sym-16571"></a>

## WriteFields

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 378 · method

```
WriteFields()
```

AST · строки 378–385

```
380 Если _bufferPos < _bufferEnd
382   Вызывает AddLeafData(_buffer.Slice(_bufferPos, _bufferEnd - _bufferPos))
383   Записывает в _bufferPos значение _bufferEnd
```

<a id="sym-16572"></a>

## Allocate

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 387 · method

```
Allocate(int length)
```

AST · строки 387–401

```
389 Если _bufferEnd + length > _buffer.Length
391   Вызывает WriteFields()
392   Записывает в _buffer значение AllocateChunk(length)
393   Записывает в _bufferPos значение 0
394   Записывает в _bufferEnd значение 0
397 Объявляет — Memory<byte> data = _buffer.Slice(_bufferEnd, length);
398 Обновляет _bufferEnd операцией += с length
400 Возвращает data
```

<a id="sym-16573"></a>

## AllocateChunk

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 408 · method

```
AllocateChunk(int minSize)
```

Явное объявление · строки 408–408

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16574"></a>

## WriteField

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 416 · method

```
WriteField(CbFieldType type, CbFieldName name, int size)
```

AST · строки 416–427

```
418 Вызывает WriteFieldHeader(type, name.Text)
420 Объявляет — Span<byte> span = Allocate(size).Span;
421 Если _openScopes.Count == 1
424   Вызывает WriteFields()
426 Возвращает span
```

<a id="sym-16575"></a>

## WriteFieldHeader

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 429 · method

```
WriteFieldHeader(CbFieldType type, Utf8String name)
```

AST · строки 429–481

```
431 Объявляет — Scope scope = _openScopes.Peek();
432 Если name.IsEmpty
434   Объявляет — CbFieldType scopeType = scope._fieldType;
435   Если !CbFieldUtils.IsArray(scopeType)
437     Выбрасывает исключение — throw new CbWriterException($"Anonymous fields are not allowed within fields of type {scopeType}");
440   Объявляет — CbFieldType elementType = scope._uniformFieldType;
441   Если elementType == CbFieldType.None
443     Записывает в Allocate(1).Span[0] значение (byte)type
445   Иначе
445     Если elementType != type
447       Выбрасывает исключение — throw new CbWriterException($"Mismatched type for uniform array - expected {elementType}, not {type}");
450   Операция — scope._itemCount++
453 Иначе
454   Объявляет — CbFieldType scopeType = scope._fieldType;
455   Если !CbFieldUtils.IsObject(scopeType)
457     Выбрасывает исключение — throw new CbWriterException($"Named fields are not allowed within fields of type {scopeType}");
460   Объявляет — CbFieldType elementType = scope._uniformFieldType;
462   Объявляет — int nameVarIntLength = VarInt.MeasureUnsigned(name.Length);
463   Если elementType == CbFieldType.None
465     Объявляет — Span<byte> buffer = Allocate(1 + nameVarIntLength + name.Length).Span;
466     Записывает в buffer[0] значение (byte)(type | CbFieldType.HasFieldName)
467     Вызывает WriteBinaryPayload(buffer[1..], name.Span)
470   Иначе
471     Если elementType != (type | CbFieldType.HasFieldName)
473       Выбрасывает исключение — throw new CbWriterException($"Mismatched type for uniform object - expected {elementType}, not {type}");
475     Объявляет — Memory<byte> buffer = Allocate(nameVarIntLength + name.Length);
476     Вызывает WriteBinaryPayload(buffer.Span, name.Span)
479   Операция — scope._itemCount++
```

<a id="sym-16576"></a>

## WriteReference

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 484 · method

```
WriteReference(ReadOnlyMemory<byte> data)
```

AST · строки 484–488

```
486 Вызывает WriteFields()
487 Вызывает AddLeafData(data)
```

<a id="sym-16577"></a>

## WriteBinaryPayload

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 495 · method

```
WriteBinaryPayload(Span<byte> output, ReadOnlySpan<byte> value)
```

AST · строки 495–501

```
497 Объявляет — int varIntLength = VarInt.WriteUnsigned(output, value.Length);
498 Записывает в output значение output[varIntLength..]
500 Вызывает value.CopyTo(output)
```

<a id="sym-16578"></a>

## GetSize

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 507 · method

```
GetSize()
```

AST · строки 507–521

```
509 Если _openScopes.Count > 1
511   Выбрасывает исключение — throw new CbWriterException("Unfinished scope in writer");
514 Объявляет — int length = 0;
515 Цикл — for (Scope? child = _rootScope._firstChild; child != null; child = child._nextSibling)
517   Обновляет length операцией += с child._length
520 Возвращает length
```

<a id="sym-16579"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 527 · method

```
CopyTo(Span<byte> buffer)
```

AST · строки 527–530

```
529 Вызывает Copy(_rootScope, buffer)
```

<a id="sym-16580"></a>

## Copy

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 532 · method

```
Copy(Scope scope, Span<byte> span)
```

AST · строки 532–544

```
534 Если scope._data.Length > 0
536   Вызывает scope._data.Span.CopyTo(span)
537   Записывает в span значение span.Slice(scope._data.Length)
539 Цикл — for (Scope? child = scope._firstChild; child != null; child = child._nextSibling)
541   Записывает в span значение Copy(child, span)
543 Возвращает span
```

<a id="sym-16581"></a>

## ComputeHash

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 550 · method

```
ComputeHash()
```

AST · строки 550–560

```
552 Область использования — using (Blake3.Hasher hasher = Blake3.Hasher.New())
554   Перебор — foreach (ReadOnlyMemory<byte> segment in GetSegments())
556     Вызывает hasher.Update(segment.Span)
558   Возвращает IoHash.FromBlake3(hasher)
```

<a id="sym-16582"></a>

## ToObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 566 · method

```
ToObject()
```

AST · строки 566–569

```
568 Возвращает new CbObject(ToByteArray())
```

<a id="sym-16583"></a>

## ToByteArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 575 · method

```
ToByteArray()
```

AST · строки 575–580

```
577 Объявляет — byte[] buffer = new byte[GetSize()];
578 Вызывает CopyTo(buffer)
579 Возвращает buffer
```

<a id="sym-16584"></a>

## GetSegments

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 586 · method

```
GetSegments()
```

AST · строки 586–591

```
588 Объявляет — List<ReadOnlyMemory<byte>> segments = [];
589 Вызывает GetSegments(_rootScope, segments)
590 Возвращает segments
```

<a id="sym-16585"></a>

## GetSegments

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 593 · method

```
GetSegments(Scope scope, List<ReadOnlyMemory<byte>> segments)
```

AST · строки 593–603

```
595 Если scope._data.Length > 0
597   Вызывает segments.Add(scope._data)
599 Цикл — for (Scope? child = scope._firstChild; child != null; child = child._nextSibling)
601   Вызывает GetSegments(child, segments)
```

<a id="sym-16586"></a>

## AsStream

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 609 · method

```
AsStream()
```

AST · строки 609–609

```
609 Результат выражения — new ReadStream(GetSegments().GetEnumerator(), GetSize())
```

<a id="sym-16587"></a>

## ReadStream

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 611 · method

```
ReadStream(IEnumerator<ReadOnlyMemory<byte>> segments, long length)
```

Границы Ctags с фрагментами · строки 611–675

```
613 Объявляет — ReadOnlyMemory<byte> _segment;
614 Объявляет — long _positionInternal;
617 Объявляет — public override bool CanRead => true;
620 Объявляет — public override bool CanSeek => false;
623 Объявляет — public override bool CanWrite => false;
626 Объявляет — public override long Length
626 Фрагмент с неоднозначным синтаксисом — { get; } = length;
629 Объявляет — public override long Position
631 Операция — get => _positionInternal
632 Фрагмент с неоднозначным синтаксисом — set => throw new NotSupportedException()
632 Операция — ;
636 Вложенное определение — public override void Flush() { }
639 Вложенное определение — public override int Read(Span<byte> buffer)
665 Вложенное определение — public override int Read(byte[] buffer, int offset, int count) => Read(buffer.AsSpan(offset, count));
668 Вложенное определение — public override long Seek(long offset, SeekOrigin origin) => throw new NotSupportedException();
671 Вложенное определение — public override void SetLength(long value) => throw new NotSupportedException();
674 Вложенное определение — public override void Write(byte[] buffer, int offset, int count) => throw new NotSupportedException();
```

<a id="sym-16588"></a>

## CbWriter

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 694 · method

```
CbWriter()
```

Границы Ctags · строки 694–696

```
695 Пустое тело функции.
```

<a id="sym-16589"></a>

## CbWriter

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 702 · method

```
CbWriter(int reserve)
```

Границы Ctags · строки 702–705

```
704 Вызывает _freeChunks.Add(new byte[reserve])
```

<a id="sym-16590"></a>

## Clear

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 710 · method

```
Clear()
```

AST · строки 710–716

```
712 Вызывает Reset()
714 Вызывает _freeChunks.AddRange(_chunks)
715 Вызывает _chunks.Clear()
```

<a id="sym-16591"></a>

## Reserve

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 722 · method

```
Reserve(int reserve)
```

AST · строки 722–729

```
724 Объявляет — int allocate = Math.Max(DefaultChunkSize, reserve);
725 Если !_freeChunks.Any(x => x.Length >= reserve)
727   Вызывает _freeChunks.Add(new byte[allocate + 4096])
```

<a id="sym-16592"></a>

## AllocateChunk

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 732 · method

```
AllocateChunk(int minSize)
```

AST · строки 732–744

```
734 Цикл — for (int idx = 0; idx < _freeChunks.Count; idx++)
736   Объявляет — byte[] data = _freeChunks[idx];
737   Если data.Length >= minSize
739     Вызывает _freeChunks.RemoveAt(idx)
740     Возвращает data
743 Возвращает new byte[Math.Max(minSize, DefaultChunkSize)]
```

<a id="sym-16593"></a>

## MeasureFieldWithLength

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 752 · method

```
MeasureFieldWithLength(int length)
```

AST · строки 752–752

```
752 Результат выражения — length + VarInt.MeasureUnsigned(length)
```

<a id="sym-16594"></a>

## WriteFieldWithLength

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 754 · method

```
WriteFieldWithLength(this ICbWriter writer, CbFieldType type, CbFieldName name, int length)
```

AST · строки 754–761

```
756 Объявляет — int fullLength = MeasureFieldWithLength(length);
757 Объявляет — Span<byte> buffer = writer.WriteField(type, name, fullLength);
759 Объявляет — int lengthLength = VarInt.WriteUnsigned(buffer, length);
760 Возвращает buffer.Slice(lengthLength)
```

<a id="sym-16595"></a>

## BeginObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 767 · method

```
BeginObject(this ICbWriter writer)
```

AST · строки 767–767

```
767 Результат выражения — writer.BeginObject(default)
```

<a id="sym-16596"></a>

## BeginArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 773 · method

```
BeginArray(this ICbWriter writer)
```

AST · строки 773–773

```
773 Результат выражения — writer.BeginArray(default, CbFieldType.None)
```

<a id="sym-16597"></a>

## BeginArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 780 · method

```
BeginArray(this ICbWriter writer, CbFieldName name)
```

AST · строки 780–780

```
780 Результат выражения — writer.BeginArray(name, CbFieldType.None)
```

<a id="sym-16598"></a>

## BeginUniformArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 787 · method

```
BeginUniformArray(this ICbWriter writer, CbFieldType fieldType)
```

AST · строки 787–787

```
787 Результат выражения — BeginUniformArray(writer, default, fieldType)
```

<a id="sym-16599"></a>

## BeginUniformArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 795 · method

```
BeginUniformArray(this ICbWriter writer, CbFieldName name, CbFieldType fieldType)
```

AST · строки 795–795

```
795 Результат выражения — writer.BeginArray(name, fieldType)
```

<a id="sym-16600"></a>

## EndUniformArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 801 · method

```
EndUniformArray(this ICbWriter writer)
```

AST · строки 801–801

```
801 Результат выражения — writer.EndArray()
```

<a id="sym-16601"></a>

## WriteFieldValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 808 · method

```
WriteFieldValue(this ICbWriter writer, CbField field)
```

AST · строки 808–808

```
808 Результат выражения — WriteField(writer, default, field)
```

<a id="sym-16602"></a>

## WriteField

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 815 · method

```
WriteField(this ICbWriter writer, CbField field)
```

AST · строки 815–815

```
815 Результат выражения — WriteField(writer, field.GetName(), field)
```

<a id="sym-16603"></a>

## WriteField

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 823 · method

```
WriteField(this ICbWriter writer, CbFieldName name, CbField field)
```

AST · строки 823–828

```
825 Объявляет — ReadOnlySpan<byte> source = field.GetPayloadView().Span;
826 Объявляет — Span<byte> target = writer.WriteField(field.GetType(), name, source.Length);
827 Вызывает source.CopyTo(target)
```

<a id="sym-16604"></a>

## WriteNullValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 834 · method

```
WriteNullValue(this ICbWriter writer)
```

AST · строки 834–834

```
834 Результат выражения — WriteNull(writer, default)
```

<a id="sym-16605"></a>

## WriteNull

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 841 · method

```
WriteNull(this ICbWriter writer, CbFieldName name)
```

AST · строки 841–841

```
841 Результат выражения — writer.WriteField(CbFieldType.Null, name, 0)
```

<a id="sym-16606"></a>

## WriteBoolValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 848 · method

```
WriteBoolValue(this ICbWriter writer, bool value)
```

AST · строки 848–848

```
848 Результат выражения — WriteBool(writer, default, value)
```

<a id="sym-16607"></a>

## WriteBool

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 856 · method

```
WriteBool(this ICbWriter writer, CbFieldName name, bool value)
```

AST · строки 856–856

```
856 Результат выражения — writer.WriteField(value ? CbFieldType.BoolTrue : CbFieldType.BoolFalse, name, 0)
```

<a id="sym-16608"></a>

## WriteIntegerValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 863 · method

```
WriteIntegerValue(this ICbWriter writer, int value)
```

AST · строки 863–863

```
863 Результат выражения — WriteInteger(writer, default, value)
```

<a id="sym-16609"></a>

## WriteIntegerValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 870 · method

```
WriteIntegerValue(this ICbWriter writer, long value)
```

AST · строки 870–870

```
870 Результат выражения — WriteInteger(writer, default, value)
```

<a id="sym-16610"></a>

## WriteInteger

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 878 · method

```
WriteInteger(this ICbWriter writer, CbFieldName name, int value)
```

AST · строки 878–878

```
878 Результат выражения — WriteInteger(writer, name, (long)value)
```

<a id="sym-16611"></a>

## WriteInteger

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 886 · method

```
WriteInteger(this ICbWriter writer, CbFieldName name, long value)
```

AST · строки 886–900

```
888 Если value >= 0
890   Объявляет — int length = VarInt.MeasureUnsigned((ulong)value);
891   Объявляет — Span<byte> data = writer.WriteField(CbFieldType.IntegerPositive, name, length);
892   Вызывает VarInt.WriteUnsigned(data, (ulong)value)
895 Иначе
896   Объявляет — int length = VarInt.MeasureUnsigned((ulong)-value);
897   Объявляет — Span<byte> data = writer.WriteField(CbFieldType.IntegerNegative, name, length);
898   Вызывает VarInt.WriteUnsigned(data, (ulong)-value)
```

<a id="sym-16612"></a>

## WriteIntegerValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 907 · method

```
WriteIntegerValue(this ICbWriter writer, ulong value)
```

AST · строки 907–907

```
907 Результат выражения — WriteInteger(writer, default, value)
```

<a id="sym-16613"></a>

## WriteInteger

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 915 · method

```
WriteInteger(this ICbWriter writer, CbFieldName name, ulong value)
```

AST · строки 915–920

```
917 Объявляет — int length = VarInt.MeasureUnsigned((ulong)value);
918 Объявляет — Span<byte> data = writer.WriteField(CbFieldType.IntegerPositive, name, length);
919 Вызывает VarInt.WriteUnsigned(data, (ulong)value)
```

<a id="sym-16614"></a>

## WriteDoubleValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 927 · method

```
WriteDoubleValue(this ICbWriter writer, double value)
```

AST · строки 927–927

```
927 Результат выражения — WriteDouble(writer, default, value)
```

<a id="sym-16615"></a>

## WriteDouble

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 935 · method

```
WriteDouble(this ICbWriter writer, CbFieldName name, double value)
```

AST · строки 935–939

```
937 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.Float64, name, sizeof(double));
938 Вызывает BinaryPrimitives.WriteDoubleBigEndian(buffer, value)
```

<a id="sym-16616"></a>

## WriteDateTimeValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 946 · method

```
WriteDateTimeValue(this ICbWriter writer, DateTime value)
```

AST · строки 946–946

```
946 Результат выражения — WriteDateTime(writer, default, value)
```

<a id="sym-16617"></a>

## WriteDateTime

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 954 · method

```
WriteDateTime(this ICbWriter writer, CbFieldName name, DateTime value)
```

AST · строки 954–958

```
956 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.DateTime, name, sizeof(long));
957 Вызывает BinaryPrimitives.WriteInt64BigEndian(buffer, value.Ticks)
```

<a id="sym-16618"></a>

## WriteHashValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 965 · method

```
WriteHashValue(this ICbWriter writer, IoHash value)
```

AST · строки 965–965

```
965 Результат выражения — WriteHash(writer, default, value)
```

<a id="sym-16619"></a>

## WriteHash

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 973 · method

```
WriteHash(this ICbWriter writer, CbFieldName name, IoHash value)
```

AST · строки 973–977

```
975 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.Hash, name, IoHash.NumBytes);
976 Вызывает value.CopyTo(buffer)
```

<a id="sym-16620"></a>

## WriteBinaryAttachmentValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 984 · method

```
WriteBinaryAttachmentValue(this ICbWriter writer, IoHash hash)
```

AST · строки 984–984

```
984 Результат выражения — WriteBinaryAttachment(writer, default, hash)
```

<a id="sym-16621"></a>

## WriteBinaryAttachment

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 992 · method

```
WriteBinaryAttachment(this ICbWriter writer, CbFieldName name, IoHash hash)
```

AST · строки 992–996

```
994 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.BinaryAttachment, name, IoHash.NumBytes);
995 Вызывает hash.CopyTo(buffer)
```

<a id="sym-16622"></a>

## WriteObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1003 · method

```
WriteObject(this ICbWriter writer, CbObject obj)
```

AST · строки 1003–1003

```
1003 Результат выражения — WriteObject(writer, default, obj)
```

<a id="sym-16623"></a>

## WriteObject

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1011 · method

```
WriteObject(this ICbWriter writer, CbFieldName name, CbObject obj)
```

AST · строки 1011–1016

```
1013 Объявляет — ReadOnlyMemory<byte> view = obj.AsField().Payload;
1014 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.Object, name, view.Length);
1015 Вызывает view.Span.CopyTo(buffer)
```

<a id="sym-16624"></a>

## WriteObjectAttachmentValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1023 · method

```
WriteObjectAttachmentValue(this ICbWriter writer, IoHash hash)
```

AST · строки 1023–1023

```
1023 Результат выражения — WriteObjectAttachment(writer, default, hash)
```

<a id="sym-16625"></a>

## WriteObjectAttachment

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1031 · method

```
WriteObjectAttachment(this ICbWriter writer, CbFieldName name, IoHash hash)
```

AST · строки 1031–1035

```
1033 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.ObjectAttachment, name, IoHash.NumBytes);
1034 Вызывает hash.CopyTo(buffer)
```

<a id="sym-16626"></a>

## WriteObjectId

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1044 · method

```
WriteObjectId(this ICbWriter writer, CbFieldName name, CbObjectId objectId)
```

AST · строки 1044–1048

```
1046 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.ObjectId, name, 12);
1047 Вызывает objectId.CopyTo(buffer)
```

<a id="sym-16627"></a>

## WriteObjectIdValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1056 · method

```
WriteObjectIdValue(this ICbWriter writer, CbObjectId objectId)
```

AST · строки 1056–1060

```
1058 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.ObjectId, default, 12);
1059 Вызывает objectId.CopyTo(buffer)
```

<a id="sym-16628"></a>

## WriteStringValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1067 · method

```
WriteStringValue(this ICbWriter writer, string value)
```

AST · строки 1067–1067

```
1067 Результат выражения — WriteUtf8StringValue(writer, new Utf8String(value))
```

<a id="sym-16629"></a>

## WriteString

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1075 · method

```
WriteString(this ICbWriter writer, CbFieldName name, string? value)
```

AST · строки 1075–1081

```
1077 Если value != null
1079   Вызывает writer.WriteUtf8String(name, new Utf8String(value))
```

<a id="sym-16630"></a>

## WriteUtf8StringValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1088 · method

```
WriteUtf8StringValue(this ICbWriter writer, Utf8String value)
```

AST · строки 1088–1088

```
1088 Результат выражения — WriteUtf8String(writer, default, value)
```

<a id="sym-16631"></a>

## WriteUtf8String

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1096 · method

```
WriteUtf8String(this ICbWriter writer, CbFieldName name, Utf8String value)
```

AST · строки 1096–1100

```
1098 Объявляет — Span<byte> buffer = WriteFieldWithLength(writer, CbFieldType.String, name, value.Length);
1099 Вызывает value.Span.CopyTo(buffer)
```

<a id="sym-16632"></a>

## WriteUuid

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1108 · method

```
WriteUuid(this ICbWriter writer, CbFieldName name, Guid value)
```

AST · строки 1108–1112

```
1110 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.Uuid, name, 16);
1111 Вызывает value.TryWriteBytes(buffer, true, out _)
```

<a id="sym-16633"></a>

## WriteUuidValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1119 · method

```
WriteUuidValue(this ICbWriter writer, Guid value)
```

AST · строки 1119–1123

```
1121 Объявляет — Span<byte> buffer = writer.WriteField(CbFieldType.Uuid, default, 16);
1122 Вызывает value.TryWriteBytes(buffer, true, out _)
```

<a id="sym-16634"></a>

## WriteBinaryReference

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1131 · method

```
WriteBinaryReference(this ICbWriter writer, CbFieldName name, ReadOnlyMemory<byte> data)
```

AST · строки 1131–1137

```
1133 Объявляет — int lengthBytes = VarInt.MeasureUnsigned(data.Length);
1134 Объявляет — Span<byte> span = writer.WriteField(CbFieldType.Binary, name, lengthBytes);
1135 Вызывает VarInt.WriteUnsigned(span, data.Length)
1136 Вызывает writer.WriteReference(data)
```

<a id="sym-16635"></a>

## WriteBinarySpanValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1144 · method

```
WriteBinarySpanValue(this ICbWriter writer, ReadOnlySpan<byte> value)
```

AST · строки 1144–1144

```
1144 Результат выражения — WriteBinarySpan(writer, default, value)
```

<a id="sym-16636"></a>

## WriteBinarySpan

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1152 · method

```
WriteBinarySpan(this ICbWriter writer, CbFieldName name, ReadOnlySpan<byte> value)
```

AST · строки 1152–1156

```
1154 Объявляет — Span<byte> buffer = WriteFieldWithLength(writer, CbFieldType.Binary, name, value.Length);
1155 Вызывает value.CopyTo(buffer)
```

<a id="sym-16637"></a>

## WriteBinaryValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1163 · method

```
WriteBinaryValue(this ICbWriter writer, ReadOnlyMemory<byte> value)
```

AST · строки 1163–1163

```
1163 Результат выражения — writer.WriteBinarySpanValue(value.Span)
```

<a id="sym-16638"></a>

## WriteBinary

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1171 · method

```
WriteBinary(this ICbWriter writer, CbFieldName name, ReadOnlyMemory<byte> value)
```

AST · строки 1171–1171

```
1171 Результат выражения — writer.WriteBinarySpan(name, value.Span)
```

<a id="sym-16639"></a>

## WriteBinaryArrayValue

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1178 · method

```
WriteBinaryArrayValue(this ICbWriter writer, byte[] value)
```

AST · строки 1178–1178

```
1178 Результат выражения — writer.WriteBinarySpanValue(value)
```

<a id="sym-16640"></a>

## WriteBinaryArray

Source/Programs/Shared/EpicGames.Serialization/CbWriter.cs, строка 1186 · method

```
WriteBinaryArray(this ICbWriter writer, CbFieldName name, byte[] value)
```

AST · строки 1186–1186

```
1186 Результат выражения — writer.WriteBinarySpan(name, value)
```

<a id="sym-16641"></a>

## ByteSwap

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 101 · method

```
ByteSwap()
```

AST · строки 101–108

```
103 Записывает в Magic значение BinaryPrimitives.ReverseEndianness(Magic)
104 Записывает в Crc32 значение BinaryPrimitives.ReverseEndianness(Crc32)
105 Записывает в BlockCount значение BinaryPrimitives.ReverseEndianness(BlockCount)
106 Записывает в TotalRawSize значение BinaryPrimitives.ReverseEndianness(TotalRawSize)
107 Записывает в TotalCompressedSize значение BinaryPrimitives.ReverseEndianness(TotalCompressedSize)
```

<a id="sym-16642"></a>

## ExtractHeader

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 116 · method

```
ExtractHeader(BinaryReader br)
```

AST · строки 116–186

```
118 Объявляет — byte[] headerData = br.ReadBytes((int)CompressedBufferHeader.HeaderLength);
120 Объявляет — using MemoryStream ms = new(headerData);
121 Объявляет — using BinaryReader reader = new(ms);
124 Объявляет — bool needsByteSwap = BitConverter.IsLittleEndian;
126 Объявляет — CompressedBufferHeader header = new() { Magic = reader.ReadUInt32(), Crc32 = reader.ReadUInt32(), Method = (CompressedBufferHeader.CompressionMethod)reader.ReadByte(), CompressionLevel = reader.ReadByte(), CompressionMethodUsed = reader.ReadByte(), BlockSizeExponent = reader.ReadByte(), BlockCount = reader.ReadUInt32(), TotalRawSize = reader.ReadUInt64(), TotalCompressedSize = reader.ReadUInt64() };
138 Объявляет — byte[] hash = reader.ReadBytes(32);
139 Записывает в header.RawHash значение hash
141 Если needsByteSwap
143   Вызывает header.ByteSwap()
146 Если header.Magic != CompressedBufferHeader.ExpectedMagic
148   Выбрасывает исключение — throw new InvalidMagicException(header.Magic, CompressedBufferHeader.ExpectedMagic);
152 Объявляет — const int MethodOffset = sizeof(uint) + sizeof(uint);
155 Объявляет — uint blocksByteUsed = header.Method != CompressedBufferHeader.CompressionMethod.None ? header.BlockCount * (uint)sizeof(uint) : 0;
157 Объявляет — byte[] crcData = new byte[blocksByteUsed + headerData.Length];
158 Вызывает Array.Copy(headerData, crcData, headerData.Length)
160 Объявляет — uint[] blocks = [];
162 Если blocksByteUsed != 0
164   Объявляет — byte[] blocksData = br.ReadBytes((int)blocksByteUsed);
166   Вызывает Array.Copy(blocksData, 0, crcData, headerData.Length, blocksData.Length)
168   Записывает в blocks значение new uint[header.BlockCount]
170   Цикл — for (int i = 0; i < header.BlockCount; i++)
172     Объявляет — ReadOnlySpan<byte> memory = new(blocksData, i * sizeof(uint), sizeof(uint));
173     Объявляет — uint compressedBlockSize = BinaryPrimitives.ReadUInt32BigEndian(memory);
174     Записывает в blocks[i] значение compressedBlockSize
178 Объявляет — uint calculatedCrc = Crc32.HashToUInt32(crcData.AsSpan(MethodOffset, (int)(CompressedBufferHeader.HeaderLength - MethodOffset + blocksByteUsed)));
180 Если header.Crc32 != calculatedCrc
182   Выбрасывает исключение — throw new InvalidHashException(header.Crc32, calculatedCrc);
185 Возвращает (header, blocks)
```

<a id="sym-16643"></a>

## WriteHeader

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 188 · method

```
WriteHeader(CompressedBufferHeader header, BinaryWriter writer)
```

AST · строки 188–217

```
191 Объявляет — bool needsByteSwap = BitConverter.IsLittleEndian;
192 Если needsByteSwap
194   Вызывает header.ByteSwap()
197 Вызывает writer.Write(header.Magic)
198 Вызывает writer.Write(header.Crc32)
199 Вызывает writer.Write((byte)header.Method)
200 Вызывает writer.Write((byte)header.CompressionLevel)
201 Вызывает writer.Write((byte)header.CompressionMethodUsed)
202 Вызывает writer.Write((byte)header.BlockSizeExponent)
203 Вызывает writer.Write(header.BlockCount)
204 Вызывает writer.Write(header.TotalRawSize)
205 Вызывает writer.Write(header.TotalCompressedSize)
206 Вызывает writer.Write(header.RawHash, 0, 20)
207 Цикл — for (int i = 0; i < 12; i++)
210   Вызывает writer.Write((byte)0)
213 Если needsByteSwap
215   Вызывает header.ByteSwap()
```

<a id="sym-16644"></a>

## DecompressContentAsync

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 228 · method

```
DecompressContentAsync(Stream sourceStream, ulong streamSize, Stream targetStream, CancellationToken cancellationToken = default)
```

AST · строки 228–271

```
230 Объявляет — using BinaryReader br = new(sourceStream);
231 Записывает в (CompressedBufferHeader header, uint[] compressedBlockSizes) значение ExtractHeader(br)
233 Если streamSize != header.TotalCompressedSize
235   Выбрасывает исключение — throw new Exception($"Expected stream to be {header.TotalCompressedSize} but it was {streamSize}");
238 Объявляет — ulong decompressedPayloadOffset = 0;
240 Объявляет — bool willHaveBlocks = header.Method != CompressedBufferHeader.CompressionMethod.None;
241 Если willHaveBlocks
243   Объявляет — ulong blockSize = 1ul << header.BlockSizeExponent;
245   Перебор — foreach (uint compressedBlockSize in compressedBlockSizes)
247     Объявляет — ulong rawBlockSize = Math.Min(header.TotalRawSize - decompressedPayloadOffset, blockSize);
248     Объявляет — byte[] compressedPayload = br.ReadBytes((int)compressedBlockSize);
250     Объявляет — int writtenBytes;
252     Если rawBlockSize == compressedBlockSize
254       Записывает в writtenBytes значение (int)rawBlockSize
255       Вызывает targetStream.Write(compressedPayload)
258     Иначе
259       Записывает в writtenBytes значение DecompressPayload(compressedPayload, header, rawBlockSize, targetStream)
262     Обновляет decompressedPayloadOffset операцией += с (uint)writtenBytes
266 Иначе
267   Операция — await sourceStream.CopyToAsync(targetStream, cancellationToken)
270 Возвращает header
```

<a id="sym-16645"></a>

## DecompressPayload

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 273 · method

```
DecompressPayload(ReadOnlySpan<byte> compressedPayload, CompressedBufferHeader header, ulong rawBlockSize, Stream target)
```

AST · строки 273–294

```
275 Выбор ветви — switch (header.Method)
276   Операция — { case CompressedBufferHeader.CompressionMethod.None: target.Write(compressedPayload); return compressedPayload.Length; case CompressedBufferHeader.CompressionMethod.Oodle: { byte[] result = new byte[rawBlockSize]; long writtenBytes = Oodle.Decompress(compressedPayload, result); if (writtenBytes == 0) { throw new Exception("Failed to run oodle decompress"); } target.Write(result); return (int)writtenBytes; } default: throw new NotImplementedException($"Method {header.Method} is not a supported value"); }
```

<a id="sym-16646"></a>

## CompressContent

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 304 · method

```
CompressContent(Stream s, OodleCompressorType method, OodleCompressionLevel compressionLevel, byte[] rawContents)
```

AST · строки 304–321

```
306 Объявляет — const long DefaultBlockSize = 256 * 1024;
307 Объявляет — long blockSize = DefaultBlockSize;
308 Объявляет — long blockCount = (rawContents.LongLength + blockSize - 1) / blockSize;
309 Объявляет — Span<byte> contentsSpan = new(rawContents);
310 Объявляет — List<byte[]> blocks = [];
312 Цикл — for (int i = 0; i < blockCount; i++)
314   Объявляет — int rawBlockSize = Math.Min(rawContents.Length - (i * (int)blockSize), (int)blockSize);
315   Объявляет — Span<byte> bufferToCompress = contentsSpan.Slice((int)(i * blockSize), rawBlockSize);
317   Вызывает blocks.Add(bufferToCompress.ToArray())
320 Возвращает CompressContent(s, method, compressionLevel, blocks, blockSize)
```

<a id="sym-16647"></a>

## CompressContent

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 331 · method

```
CompressContent(Stream s, OodleCompressorType method, OodleCompressionLevel compressionLevel, Stream sourceStream)
```

AST · строки 331–348

```
333 Объявляет — const long DefaultBlockSize = 256 * 1024;
334 Объявляет — long blockSize = DefaultBlockSize;
335 Объявляет — long blockCount = (sourceStream.Length + blockSize - 1) / blockSize;
336 Объявляет — List<byte[]> blocks = [];
338 Цикл — for (int i = 0; i < blockCount; i++)
340   Объявляет — long rawBlockSize = Math.Min(sourceStream.Length - (i * blockSize), blockSize);
341   Объявляет — byte[] bufferToCompress = new byte[(int)rawBlockSize];
343   Вызывает sourceStream.ReadFixedLengthBytes(bufferToCompress)
344   Вызывает blocks.Add(bufferToCompress)
347 Возвращает CompressContent(s, method, compressionLevel, blocks, blockSize)
```

<a id="sym-16648"></a>

## CompressContent

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 360 · method

```
CompressContent(Stream s, OodleCompressorType method, OodleCompressionLevel compressionLevel, List<byte[]> blocks, long blockSize)
```

AST · строки 360–423

```
362 Объявляет — long blockCount = blocks.Count;
364 Объявляет — byte blockSizeExponent = (byte)Math.Floor(Math.Log2(blockSize));
366 Объявляет — List<byte[]> compressedBlocks = [];
367 Объявляет — using Hasher hasher = Hasher.New();
369 Объявляет — ulong uncompressedContentLength = (ulong)blocks.Sum(b => b.LongLength);
371 Объявляет — ulong compressedContentLength = CompressedBufferHeader.HeaderLength;
372 Цикл — for (int i = 0; i < blockCount; i++)
374   Объявляет — int rawBlockSize = blocks[i].Length;
375   Объявляет — byte[] bufferToCompress = blocks[i];
376   Вызывает hasher.UpdateWithJoin(new ReadOnlySpan<byte>(bufferToCompress, 0, rawBlockSize))
377   Объявляет — int maxSize = Oodle.MaximumOutputSize(method, rawBlockSize);
378   Объявляет — byte[] compressedBlock = new byte[maxSize];
379   Объявляет — long encodedSize = Oodle.Compress(method, bufferToCompress, compressedBlock, compressionLevel);
381   Если encodedSize == 0
383     Выбрасывает исключение — throw new Exception("Failed to compress content");
386   Объявляет — byte[] actualCompressedBlock = new byte[encodedSize];
387   Вызывает Array.Copy(compressedBlock, actualCompressedBlock, encodedSize)
388   Вызывает compressedBlocks.Add(actualCompressedBlock)
389   Обновляет compressedContentLength операцией += с (ulong)encodedSize
391 Обновляет compressedContentLength операцией += с (uint)(sizeof(uint) * blockCount)
393 Объявляет — Hash blake3Hash = hasher.Finalize();
394 Объявляет — byte[] hashData = blake3Hash.AsSpan().Slice(0, 20).ToArray();
395 Объявляет — IoHash hash = new(hashData);
397 Объявляет — CompressedBufferHeader header = new() { Magic = CompressedBufferHeader.ExpectedMagic, Crc32 = 0, Method = CompressedBufferHeader.CompressionMethod.Oodle, CompressionLevel = (byte)compressionLevel, CompressionMethodUsed = (byte)method, BlockSizeExponent = blockSizeExponent, BlockCount = (uint)blockCount, TotalRawSize = (ulong)uncompressedContentLength, TotalCompressedSize = (ulong)compressedContentLength, RawHash = hashData };
411 Объявляет — byte[] headerAndBlocks = WriteHeaderToBuffer(header, [.. compressedBlocks.Select(b => (uint)b.Length)]);
413 Объявляет — using BinaryWriter writer = new(s, Encoding.Default, leaveOpen: true);
415 Вызывает writer.Write(headerAndBlocks)
417 Цикл — for (int i = 0; i < blockCount; i++)
419   Вызывает writer.Write(compressedBlocks[i])
422 Возвращает hash
```

<a id="sym-16649"></a>

## WriteHeaderToBuffer

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 425 · method

```
WriteHeaderToBuffer(CompressedBufferHeader header, uint[] compressedBlockLengths)
```

AST · строки 425–463

```
427 Объявляет — uint blockCount = header.BlockCount;
428 Объявляет — uint blocksByteUsed = blockCount * sizeof(uint);
430 Объявляет — byte[] headerBuffer = new byte[CompressedBufferHeader.HeaderLength + blocksByteUsed];
434 Объявляет — using MemoryStream ms = new(headerBuffer);
435 Объявляет — using BinaryWriter writer = new(ms);
437 Вызывает WriteHeader(header, writer)
439 Цикл — for (int i = 0; i < blockCount; i++)
441   Объявляет — uint value = compressedBlockLengths[i];
442   Если BitConverter.IsLittleEndian
444     Записывает в value значение BinaryPrimitives.ReverseEndianness(value)
446   Вызывает writer.Write(value)
451 Объявляет — const int MethodOffset = sizeof(uint) + sizeof(uint);
452 Объявляет — uint calculatedCrc = Crc32.HashToUInt32(headerBuffer.AsSpan(MethodOffset, (int)(CompressedBufferHeader.HeaderLength - MethodOffset + blocksByteUsed)));
453 Записывает в header.Crc32 значение calculatedCrc
457 Объявляет — using MemoryStream ms = new(headerBuffer);
458 Объявляет — using BinaryWriter writer = new(ms);
459 Вызывает WriteHeader(header, writer)
462 Возвращает headerBuffer
```

<a id="sym-16650"></a>

## InvalidHashException

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 471 · method

```
InvalidHashException(uint headerCrc32, uint calculatedCrc)
```

Комментарий исходника

```
<summary>
Thrown when the crc32 of the header does not align with the decompressed content, usually indicating that the full content was not present.
</summary>
<param name="headerCrc32"></param>
<param name="calculatedCrc"></param>
```

<a id="sym-16651"></a>

## InvalidMagicException

Source/Programs/Shared/EpicGames.Serialization/CompressedBuffer.cs, строка 479 · method

```
InvalidMagicException(uint headerMagic, uint expectedMagic)
```

Комментарий исходника

```
<summary>
Thrown when a byte buffer is encountered that is not a compressed buffer
</summary>
<param name="headerMagic"></param>
<param name="expectedMagic"></param>
```

<a id="sym-16652"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbArrayConverter.cs, строка 15 · method

```
Read(CbField field)
```

AST · строки 15–28

```
17 Если field.IsNull()
19   Возвращает null!
22 Объявляет — List<T> list = [];
23 Перебор — foreach (CbField elementField in field)
25   Вызывает list.Add(CbSerializer.Deserialize<T>(elementField))
27 Возвращает [.. list]
```

<a id="sym-16653"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbArrayConverter.cs, строка 31 · method

```
Write(CbWriter writer, T[] list)
```

AST · строки 31–46

```
33 Если list == null
35   Вызывает writer.WriteNullValue()
38 Иначе
39   Вызывает writer.BeginArray()
40   Перебор — foreach (T element in list)
42     Вызывает CbSerializer.Serialize<T>(writer, element)
44   Вызывает writer.EndArray()
```

<a id="sym-16654"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbArrayConverter.cs, строка 49 · method

```
WriteNamed(CbWriter writer, CbFieldName name, T[] array)
```

AST · строки 49–64

```
51 Если array == null
53   Вызывает writer.WriteNull(name)
56 Иначе
57   Вызывает writer.BeginArray(name)
58   Перебор — foreach (T element in array)
60     Вызывает CbSerializer.Serialize<T>(writer, element)
62   Вызывает writer.EndArray()
```

<a id="sym-16655"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbArrayConverter.cs, строка 73 · method

```
CreateConverter(Type type)
```

AST · строки 73–82

```
75 Если type.IsArray
77   Объявляет — Type elementType = type.GetElementType()!;
78   Объявляет — Type converterType = typeof(CbArrayConverter<>).MakeGenericType(elementType);
79   Возвращает (CbConverter)Activator.CreateInstance(converterType)!
81 Возвращает null
```

<a id="sym-16656"></a>

## MatchName

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 21 · method

```
MatchName(CbField field, int idx)
```

AST · строки 21–24

```
23 Возвращает field.Name == Names![idx]
```

<a id="sym-16657"></a>

## Create

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 43 · method

```
Create(Type classType)
```

AST · строки 43–53

```
45 Объявляет — CbClassConverterMethods? methods;
46 Если !s_typeToMethods.TryGetValue(classType, out methods)
48   Записывает в methods значение new CbClassConverterMethods(classType)
49   Вызывает s_typeToMethods.Add(classType, methods)
50   Вызывает methods.GenerateBytecode()
52 Возвращает methods
```

<a id="sym-16658"></a>

## CbClassConverterMethods

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 55 · method

```
CbClassConverterMethods(Type classType)
```

Границы Ctags · строки 55–76

```
57 Записывает в ClassType значение classType
58 Записывает в IsPolymorphic значение (classType.GetCustomAttribute<CbPolymorphicAttribute>(true) != null)
60 Записывает в ReadConcreteMethod значение new DynamicMethod($"ReadConcrete_{classType.Name}", classType, [typeof(CbField)])
61 Записывает в WriteConcreteContentsMethod значение new DynamicMethod($"WriteConcreteContents_{classType.Name}", null, [typeof(CbWriter), classType])
63 Записывает в WriteMethod значение new DynamicMethod($"Write_{classType.Name}", null, [typeof(CbWriter), classType])
64 Записывает в WriteNamedMethod значение new DynamicMethod($"WriteNamed_{classType.Name}", null, [typeof(CbWriter), typeof(CbFieldName), classType])
66 Если IsPolymorphic
68   Записывает в ReadMethod значение new DynamicMethod($"Read_{classType.Name}", classType, [typeof(CbField)])
69   Записывает в WriteContentsMethod значение new DynamicMethod($"WriteContents_{classType.Name}", null, [typeof(CbWriter), classType])
72 Иначе
73   Записывает в ReadMethod значение ReadConcreteMethod
74   Записывает в WriteContentsMethod значение WriteConcreteContentsMethod
```

<a id="sym-16659"></a>

## GenerateBytecode

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 78 · method

```
GenerateBytecode()
```

AST · строки 78–113

```
81 Вызывает CreateConcreteObjectReader(ClassType, ReadConcreteMethod.GetILGenerator())
82 Вызывает CreateConcreteObjectContentsWriter(ClassType, WriteConcreteContentsMethod.GetILGenerator())
84 Вызывает CreateObjectWriter(WriteMethod.GetILGenerator(), WriteContentsMethod)
85 Вызывает CreateNamedObjectWriter(WriteNamedMethod.GetILGenerator(), WriteContentsMethod)
88 Если IsPolymorphic
91   Объявляет — Type dispatchType = typeof(CbPolymorphicDispatch<>).MakeGenericType(ClassType);
95   Объявляет — ILGenerator generator = ReadMethod.GetILGenerator();
96   Вызывает generator.Emit(OpCodes.Ldarg_0)
97   Вызывает generator.Emit(OpCodes.Call, dispatchType.GetMethod(nameof(CbPolymorphicDispatch<object>.Read))!)
98   Вызывает generator.Emit(OpCodes.Ret)
103   Объявляет — ILGenerator generator = WriteContentsMethod.GetILGenerator();
104   Вызывает generator.Emit(OpCodes.Ldarg_0)
105   Вызывает generator.Emit(OpCodes.Ldarg_1)
106   Вызывает generator.Emit(OpCodes.Call, dispatchType.GetMethod(nameof(CbPolymorphicDispatch<object>.WriteContents))!)
107   Вызывает generator.Emit(OpCodes.Ret)
111   Вызывает PopulateDispatchType(ClassType, dispatchType)
```

<a id="sym-16660"></a>

## PopulateDispatchType

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 115 · method

```
PopulateDispatchType(Type classType, Type dispatchType)
```

AST · строки 115–164

```
117 Объявляет — Dictionary<Utf8String, Type> discriminatorToKnownType = [];
119 Объявляет — Type[] knownTypes = classType.Assembly.GetTypes();
120 Перебор — foreach (Type knownType in knownTypes)
122   Если knownType.IsClass && !knownType.IsAbstract
124     Цикл — for (Type? baseType = knownType; baseType != null; baseType = baseType.BaseType)
126       Если baseType == classType
128         Объявляет — CbDiscriminatorAttribute discriminator = knownType.GetCustomAttribute<CbDiscriminatorAttribute>() ?? throw new NotSupportedException();
129         Записывает в discriminatorToKnownType[new Utf8String(discriminator.Name)] значение knownType
136 Объявляет — Dictionary<Utf8String, Func<CbField, object>> nameToReadFunc = (Dictionary<Utf8String, Func<CbField, object>>)dispatchType.GetField(nameof(CbPolymorphicDispatch<object>.NameToReadFunc))!.GetValue(null)!;
137 Объявляет — Dictionary<Type, Action<CbWriter, object>> typeToWriteContentsFunc = (Dictionary<Type, Action<CbWriter, object>>)dispatchType.GetField(nameof(CbPolymorphicDispatch<object>.TypeToWriteContentsFunc))!.GetValue(null)!;
139 Перебор — foreach ((Utf8String name, Type knownType) in discriminatorToKnownType)
141   Объявляет — CbClassConverterMethods methods = Create(knownType);
144   Объявляет — DynamicMethod dynamicMethod = new("_", typeof(object), [typeof(CbField)]);
145   Объявляет — ILGenerator generator = dynamicMethod.GetILGenerator();
146   Вызывает generator.Emit(OpCodes.Ldarg_0)
147   Вызывает generator.Emit(OpCodes.Call, methods.ReadConcreteMethod)
148   Вызывает generator.Emit(OpCodes.Castclass, typeof(object))
149   Вызывает generator.Emit(OpCodes.Ret)
150   Записывает в nameToReadFunc[name] значение CreateDelegate<Func<CbField, object>>(dynamicMethod)
154   Объявляет — DynamicMethod dynamicMethod = new("_", null, [typeof(CbWriter), typeof(object)]);
155   Объявляет — ILGenerator generator = dynamicMethod.GetILGenerator();
156   Вызывает generator.Emit(OpCodes.Ldarg_0)
157   Вызывает generator.Emit(OpCodes.Ldarg_1)
158   Вызывает generator.Emit(OpCodes.Castclass, knownType)
159   Вызывает generator.Emit(OpCodes.Call, methods.WriteConcreteContentsMethod)
160   Вызывает generator.Emit(OpCodes.Ret)
161   Записывает в typeToWriteContentsFunc[knownType] значение CreateDelegate<Action<CbWriter, object>>(dynamicMethod)
```

<a id="sym-16661"></a>

## CreateObjectWriter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 166 · method

```
CreateObjectWriter(ILGenerator generator, DynamicMethod contentsWriter)
```

AST · строки 166–185

```
168 Вызывает generator.Emit(OpCodes.Ldarg_1)
170 Объявляет — Label skipLabel = generator.DefineLabel();
171 Вызывает generator.Emit(OpCodes.Brfalse, skipLabel)
173 Вызывает generator.Emit(OpCodes.Ldarg_0)
174 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbWriter>(x => x.BeginObject()), null)
176 Вызывает generator.Emit(OpCodes.Ldarg_0)
177 Вызывает generator.Emit(OpCodes.Ldarg_1)
178 Вызывает generator.EmitCall(OpCodes.Call, contentsWriter, null)
180 Вызывает generator.Emit(OpCodes.Ldarg_0)
181 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbWriter>(x => x.EndObject()), null)
183 Вызывает generator.MarkLabel(skipLabel)
184 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-16662"></a>

## CreateNamedObjectWriter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 187 · method

```
CreateNamedObjectWriter(ILGenerator generator, DynamicMethod contentsWriter)
```

AST · строки 187–207

```
189 Вызывает generator.Emit(OpCodes.Ldarg_2)
191 Объявляет — Label skipLabel = generator.DefineLabel();
192 Вызывает generator.Emit(OpCodes.Brfalse, skipLabel)
194 Вызывает generator.Emit(OpCodes.Ldarg_0)
195 Вызывает generator.Emit(OpCodes.Ldarg_1)
196 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbWriter>(x => x.BeginObject(default)), null)
198 Вызывает generator.Emit(OpCodes.Ldarg_0)
199 Вызывает generator.Emit(OpCodes.Ldarg_2)
200 Вызывает generator.EmitCall(OpCodes.Call, contentsWriter, null)
202 Вызывает generator.Emit(OpCodes.Ldarg_0)
203 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbWriter>(x => x.EndObject()), null)
205 Вызывает generator.MarkLabel(skipLabel)
206 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-16663"></a>

## CreateConcreteObjectContentsWriter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 209 · method

```
CreateConcreteObjectContentsWriter(Type type, ILGenerator generator)
```

AST · строки 209–275

```
212 Объявляет — (Utf8String Name, PropertyInfo Property)[] properties = GetProperties(type);
215 Объявляет — Type reflectedType = typeof(CbReflectedTypeInfo<>).MakeGenericType(type);
216 Объявляет — FieldInfo namesField = reflectedType.GetField(nameof(CbReflectedTypeInfo<object>.Names))!;
217 Вызывает namesField.SetValue(null, properties.Select(x => x.Name).ToArray())
220 Объявляет — CbDiscriminatorAttribute? discriminator = type.GetCustomAttribute<CbDiscriminatorAttribute>();
221 Если discriminator != null
223   Объявляет — FieldInfo discriminatorKeyField = GetFieldInfo(() => s_discriminatorKey);
224   Вызывает generator.Emit(OpCodes.Ldarg_0)
225   Вызывает generator.Emit(OpCodes.Ldsfld, discriminatorKeyField)
226   Вызывает generator.Emit(OpCodes.Ldstr, discriminator.Name)
227   Вызывает generator.Emit(OpCodes.Call, GetMethodInfo<CbWriter>(x => x.WriteString(default, null!)))
231 Цикл — for (int idx = 0; idx < properties.Length; idx++)
233   Объявляет — PropertyInfo property = properties[idx].Property;
234   Объявляет — Type propertyType = property.PropertyType;
237   Вызывает generator.Emit(OpCodes.Ldarg_1)
238   Вызывает generator.EmitCall(OpCodes.Call, property.GetMethod!, null)
240   Объявляет — Label skipLabel = generator.DefineLabel();
242   Объявляет — MethodInfo writeMethod;
243   Если s_typeToMethods.TryGetValue(propertyType, out CbClassConverterMethods? dynamicMethods)
245     Вызывает generator.Emit(OpCodes.Dup)
246     Вызывает generator.Emit(OpCodes.Brfalse, skipLabel)
247     Записывает в writeMethod значение dynamicMethods.WriteNamedMethod
250   Иначе
251     Объявляет — ICbConverterMethods methods = CbConverterMethods.Get(property);
252     Записывает в writeMethod значение methods.WriteNamedMethod
256   Объявляет — LocalBuilder local = generator.DeclareLocal(propertyType);
257   Вызывает generator.Emit(OpCodes.Dup)
258   Вызывает generator.Emit(OpCodes.Stloc, local)
261   Вызывает generator.Emit(OpCodes.Ldarg_0)
263   Вызывает generator.Emit(OpCodes.Ldsfld, namesField)
264   Вызывает generator.Emit(OpCodes.Ldc_I4, idx)
265   Вызывает generator.Emit(OpCodes.Ldelem, typeof(CbFieldName))
267   Вызывает generator.Emit(OpCodes.Ldloc, local)
268   Вызывает generator.EmitCall(OpCodes.Call, writeMethod, null)
271   Вызывает generator.MarkLabel(skipLabel)
272   Вызывает generator.Emit(OpCodes.Pop)
274 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-16664"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 282 · method

```
Read(CbField field)
```

AST · строки 282–286

```
284 Объявляет — Utf8String name = field.AsObject().Find(s_discriminatorKey).AsUtf8String();
285 Возвращает NameToReadFunc[name](field)
```

<a id="sym-16665"></a>

## WriteContents

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 288 · method

```
WriteContents(CbWriter writer, object value)
```

AST · строки 288–292

```
290 Объявляет — Type type = value!.GetType();
291 Вызывает TypeToWriteContentsFunc[type](writer, value)
```

<a id="sym-16666"></a>

## CreateConcreteObjectReader

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 300 · method

```
CreateConcreteObjectReader(Type type, ILGenerator generator)
```

AST · строки 300–435

```
303 Объявляет — ConstructorInfo? constructor = type.GetConstructor(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance, null, Type.EmptyTypes, null) ?? throw new CbException($"Unable to find default constructor for {type}");
307 Объявляет — (Utf8String Name, PropertyInfo Property)[] properties = GetProperties(type);
310 Объявляет — Type reflectedType = typeof(CbReflectedTypeInfo<>).MakeGenericType(type);
311 Объявляет — FieldInfo namesField = reflectedType.GetField(nameof(CbReflectedTypeInfo<object>.Names))!;
312 Вызывает namesField.SetValue(null, properties.Select(x => x.Name).ToArray())
313 Объявляет — MethodInfo matchNameMethod = reflectedType.GetMethod(nameof(CbReflectedTypeInfo<object>.MatchName))!;
316 Объявляет — LocalBuilder newObjectLocal = generator.DeclareLocal(typeof(object));
317 Вызывает generator.Emit(OpCodes.Newobj, constructor)
318 Вызывает generator.Emit(OpCodes.Stloc, newObjectLocal)
321 Вызывает generator.Emit(OpCodes.Ldarg_0)
322 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbField>(x => x.CreateIterator()), null)
325 Объявляет — LocalBuilder iteratorLocal = generator.DeclareLocal(typeof(CbFieldIterator));
326 Вызывает generator.Emit(OpCodes.Dup)
327 Вызывает generator.Emit(OpCodes.Stloc, iteratorLocal)
330 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbFieldIterator>(x => x.IsValid()), null)
331 Объявляет — Label returnLabel = generator.DefineLabel();
332 Вызывает generator.Emit(OpCodes.Brfalse, returnLabel)
335 Объявляет — LocalBuilder namesLocal = generator.DeclareLocal(typeof(Utf8String[]));
336 Вызывает generator.Emit(OpCodes.Ldsfld, namesField)
337 Вызывает generator.Emit(OpCodes.Stloc, namesLocal)
340 Объявляет — Label iterationLoopLabel = generator.DefineLabel();
341 Вызывает generator.MarkLabel(iterationLoopLabel)
344 Объявляет — LocalBuilder matchLocal = generator.DeclareLocal(typeof(bool));
345 Вызывает generator.Emit(OpCodes.Ldc_I4_0)
346 Вызывает generator.Emit(OpCodes.Stloc, matchLocal)
349 Вызывает generator.Emit(OpCodes.Ldloc, iteratorLocal)
350 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbFieldIterator>(x => x.GetCurrent()), null)
353 Объявляет — LocalBuilder fieldLocal = generator.DeclareLocal(typeof(CbField));
354 Цикл — for (int idx = 0; idx < properties.Length; idx++)
356   Объявляет — PropertyInfo property = properties[idx].Property;
359   Объявляет — MethodInfo readMethod;
360   Если s_typeToMethods.TryGetValue(property.PropertyType, out CbClassConverterMethods? dynamicMethods)
362     Записывает в readMethod значение dynamicMethods.ReadMethod
365   Иначе
366     Записывает в readMethod значение CbConverterMethods.Get(property).ReadMethod
370   Объявляет — Label skipPropertyLabel = generator.DefineLabel();
371   Вызывает generator.Emit(OpCodes.Dup)
372   Вызывает generator.Emit(OpCodes.Ldc_I4, idx)
373   Вызывает generator.Emit(OpCodes.Call, matchNameMethod)
374   Вызывает generator.Emit(OpCodes.Brfalse, skipPropertyLabel)
377   Вызывает generator.Emit(OpCodes.Stloc, fieldLocal)
380   Если property.SetMethod != null
383     Вызывает generator.Emit(OpCodes.Ldloc, newObjectLocal)
384     Вызывает generator.Emit(OpCodes.Ldloc, fieldLocal)
385     Вызывает generator.EmitCall(OpCodes.Call, readMethod, null)
386     Вызывает generator.EmitCall(OpCodes.Call, property.SetMethod!, null)
388   Иначе
388     Если TryGetCollectionCopyMethod(property.PropertyType, out MethodInfo? copyMethod)
391       Вызывает generator.Emit(OpCodes.Ldloc, fieldLocal)
392       Вызывает generator.EmitCall(OpCodes.Call, readMethod, null)
393       Вызывает generator.Emit(OpCodes.Ldloc, newObjectLocal)
394       Вызывает generator.EmitCall(OpCodes.Call, property.GetMethod!, null)
395       Вызывает generator.EmitCall(OpCodes.Call, copyMethod, null)
398     Иначе
399       Выбрасывает исключение — throw new CbException($"Unable to write to property {property.Name}");
403   Вызывает generator.Emit(OpCodes.Ldloc, iteratorLocal)
404   Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbFieldIterator>(x => x.MoveNext()), null)
405   Вызывает generator.Emit(OpCodes.Brfalse, returnLabel)
408   Вызывает generator.Emit(OpCodes.Ldc_I4_1)
409   Вызывает generator.Emit(OpCodes.Stloc, matchLocal)
412   Вызывает generator.Emit(OpCodes.Ldloc, iteratorLocal)
413   Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbFieldIterator>(x => x.GetCurrent()), null)
416   Вызывает generator.MarkLabel(skipPropertyLabel)
420 Вызывает generator.Emit(OpCodes.Pop)
423 Вызывает generator.Emit(OpCodes.Ldloc, matchLocal)
424 Вызывает generator.Emit(OpCodes.Brtrue, iterationLoopLabel)
427 Вызывает generator.Emit(OpCodes.Ldloc, iteratorLocal)
428 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbFieldIterator>(x => x.MoveNext()), null)
429 Вызывает generator.Emit(OpCodes.Brtrue, iterationLoopLabel)
432 Вызывает generator.MarkLabel(returnLabel)
433 Вызывает generator.Emit(OpCodes.Ldloc, newObjectLocal)
434 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-16667"></a>

## TryGetCollectionCopyMethod

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 437 · method

```
TryGetCollectionCopyMethod(Type type, [NotNullWhen(true)] out MethodInfo? method)
```

AST · строки 437–451

```
439 Перебор — foreach (Type interfaceType in type.GetInterfaces())
441   Если interfaceType.IsGenericType && interfaceType.GetGenericTypeDefinition() == typeof(ICollection<>)
443     Объявляет — MethodInfo genericMethod = typeof(CbClassConverterMethods).GetMethod(nameof(CopyCollection), BindingFlags.Static | BindingFlags.NonPublic)!;
444     Записывает в method значение genericMethod.MakeGenericMethod(interfaceType, interfaceType.GetGenericArguments()[0])
445     Возвращает true
449 Записывает в method значение null
450 Возвращает false
```

<a id="sym-16668"></a>

## GetProperties

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 461 · method

```
GetProperties(Type type)
```

AST · строки 461–482

```
463 Объявляет — List<(Utf8String, PropertyInfo)> propertyList = [];
464 Перебор — foreach (PropertyInfo property in type.GetProperties(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance))
466   Объявляет — CbIgnoreAttribute? ignoreAttribute = property.GetCustomAttribute<CbIgnoreAttribute>();
467   Если ignoreAttribute == null
469     Объявляет — CbFieldAttribute? attribute = property.GetCustomAttribute<CbFieldAttribute>();
470     Если attribute != null || (property.GetGetMethod()?.IsPublic ?? false)
472       Объявляет — Utf8String name = new(attribute?.Name ?? property.Name);
473       Вызывает propertyList.Add((name, property))
477 Если propertyList.Count == 0 && type.GetCustomAttribute<CbObjectAttribute>() == null
479   Выбрасывает исключение — throw new CbEmptyClassException(type);
481 Возвращает [.. propertyList]
```

<a id="sym-16669"></a>

## GetFieldInfo

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 484 · method

```
GetFieldInfo(Expression<Func<T>> expr)
```

AST · строки 484–487

```
486 Возвращает (FieldInfo)((MemberExpression)expr.Body).Member
```

<a id="sym-16670"></a>

## GetMethodInfo

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 489 · method

```
GetMethodInfo(Expression<Action> expr)
```

AST · строки 489–492

```
491 Возвращает ((MethodCallExpression)expr.Body).Method
```

<a id="sym-16671"></a>

## GetMethodInfo

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 494 · method

```
GetMethodInfo(Expression<Action<T>> expr)
```

AST · строки 494–497

```
496 Возвращает ((MethodCallExpression)expr.Body).Method
```

<a id="sym-16672"></a>

## CbClassConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 508 · method

```
CbClassConverter()
```

Границы Ctags · строки 508–515

```
510 Записывает в _methods значение CbClassConverterMethods.Create(typeof(T))
512 Записывает в _readFunc значение CreateDelegate<Func<CbField, T>>(_methods.ReadMethod)
513 Записывает в _writeFunc значение CreateDelegate<Action<CbWriter, T>>(_methods.WriteMethod)
514 Записывает в _writeNamedFunc значение CreateDelegate<Action<CbWriter, CbFieldName, T>>(_methods.WriteNamedMethod)
```

<a id="sym-16673"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 527 · method

```
Write(CbWriter writer, T value)
```

AST · строки 527–527

```
527 Результат выражения — _writeFunc(writer, value)
```

<a id="sym-16674"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 529 · method

```
WriteNamed(CbWriter writer, CbFieldName name, T value)
```

AST · строки 529–529

```
529 Результат выражения — _writeNamedFunc(writer, name, value)
```

<a id="sym-16675"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbClassConverter.cs, строка 534 · method

```
CreateConverter(Type type)
```

AST · строки 534–550

```
536 Объявляет — CbConverter? converter = null;
537 Если type.IsClass
539   Объявляет — Type converterType = typeof(CbClassConverter<>).MakeGenericType(type);
540   Защищённый блок — try
542     Записывает в converter значение (CbConverter?)Activator.CreateInstance(converterType)
544     Обработчик исключения — catch (TargetInvocationException ex) when (ex.InnerException is not null)
546       Выбрасывает исключение — throw ex.InnerException;
549 Возвращает converter
```

<a id="sym-16676"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbDictionaryConverter.cs, строка 15 · method

```
Read(CbField field)
```

AST · строки 15–42

```
17 Если field.IsNull()
19   Возвращает null!
22 Объявляет — Dictionary<TKey, TValue> dictionary = [];
23 Перебор — foreach (CbField element in field)
25   Объявляет — IEnumerator<CbField> enumerator = element.AsArray().GetEnumerator();
27   Если !enumerator.MoveNext()
29     Выбрасывает исключение — throw new CbException("Missing key for dictionary entry");
31   Объявляет — TKey key = CbSerializer.Deserialize<TKey>(enumerator.Current);
33   Если !enumerator.MoveNext()
35     Выбрасывает исключение — throw new CbException("Missing value for dictionary entry");
37   Объявляет — TValue value = CbSerializer.Deserialize<TValue>(enumerator.Current);
39   Вызывает dictionary.Add(key, value)
41 Возвращает dictionary
```

<a id="sym-16677"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbDictionaryConverter.cs, строка 45 · method

```
Write(CbWriter writer, Dictionary<TKey, TValue> value)
```

AST · строки 45–63

```
47 Если value == null
49   Вызывает writer.WriteNullValue()
52 Иначе
53   Вызывает writer.BeginUniformArray(CbFieldType.Array)
54   Перебор — foreach (KeyValuePair<TKey, TValue> pair in value)
56     Вызывает writer.BeginArray()
57     Вызывает CbSerializer.Serialize(writer, pair.Key)
58     Вызывает CbSerializer.Serialize(writer, pair.Value)
59     Вызывает writer.EndArray()
61   Вызывает writer.EndUniformArray()
```

<a id="sym-16678"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbDictionaryConverter.cs, строка 66 · method

```
WriteNamed(CbWriter writer, CbFieldName name, Dictionary<TKey, TValue> value)
```

AST · строки 66–84

```
68 Если value == null
70   Вызывает writer.WriteNull(name)
72 Иначе
72   Если value.Count > 0
74     Вызывает writer.BeginUniformArray(name, CbFieldType.Array)
75     Перебор — foreach (KeyValuePair<TKey, TValue> pair in value)
77       Вызывает writer.BeginArray()
78       Вызывает CbSerializer.Serialize(writer, pair.Key)
79       Вызывает CbSerializer.Serialize(writer, pair.Value)
80       Вызывает writer.EndArray()
82     Вызывает writer.EndUniformArray()
```

<a id="sym-16679"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbDictionaryConverter.cs, строка 93 · method

```
CreateConverter(Type type)
```

AST · строки 93–111

```
95 Если type.IsGenericType && type.GetGenericTypeDefinition() == typeof(Dictionary<,>)
97   Объявляет — Type? keyType = type.GetGenericArguments().FirstOrDefault();
98   Если keyType == typeof(string)
101     Объявляет — Type converterType = typeof(CbStringDictionaryConverter<>).MakeGenericType(type.GenericTypeArguments[1..]);
102     Возвращает (CbConverter)Activator.CreateInstance(converterType)!
105   Иначе
106     Объявляет — Type converterType = typeof(CbDictionaryConverter<,>).MakeGenericType(type.GenericTypeArguments);
107     Возвращает (CbConverter)Activator.CreateInstance(converterType)!
110 Возвращает null
```

<a id="sym-16680"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbDictionaryConverter.cs, строка 120 · method

```
Read(CbField field)
```

AST · строки 120–137

```
122 Если field.IsNull()
124   Возвращает null!
127 Объявляет — Dictionary<string, TValue> dictionary = [];
128 Перебор — foreach (CbField element in field)
130   Объявляет — string key = element.Name.ToString();
132   Объявляет — TValue value = CbSerializer.Deserialize<TValue>(element);
134   Вызывает dictionary.Add(key, value)
136 Возвращает dictionary
```

<a id="sym-16681"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbDictionaryConverter.cs, строка 140 · method

```
Write(CbWriter writer, Dictionary<string, TValue> value)
```

AST · строки 140–155

```
142 Если value == null
144   Вызывает writer.WriteNullValue()
147 Иначе
148   Вызывает writer.BeginObject()
149   Перебор — foreach (KeyValuePair<string, TValue> pair in value)
151     Вызывает CbSerializer.Serialize(writer, pair.Key, pair.Value)
153   Вызывает writer.EndObject()
```

<a id="sym-16682"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbDictionaryConverter.cs, строка 158 · method

```
WriteNamed(CbWriter writer, CbFieldName name, Dictionary<string, TValue> value)
```

AST · строки 158–173

```
160 Если value == null
162   Вызывает writer.WriteNull(name)
164 Иначе
164   Если value.Count > 0
166     Вызывает writer.BeginObject(name)
167     Перебор — foreach (KeyValuePair<string, TValue> pair in value)
169       Вызывает CbSerializer.Serialize(writer, pair.Key, pair.Value)
171     Вызывает writer.EndObject()
```

<a id="sym-16683"></a>

## CbEnumConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 16 · method

```
CbEnumConverter()
```

Границы Ctags · строки 16–31

```
18 Объявляет — Type type = typeof(T);
20 Записывает в ReadMethod значение new DynamicMethod($"Read_{type.Name}", type, [typeof(CbField)])
21 Вызывает CreateEnumReader(ReadMethod.GetILGenerator())
22 Записывает в _readFunc значение (Func<CbField, T>)ReadMethod.CreateDelegate(typeof(Func<CbField, T>))
24 Записывает в WriteMethod значение new DynamicMethod($"Write_{type.Name}", null, [typeof(CbWriter), type])
25 Вызывает CreateEnumWriter(WriteMethod.GetILGenerator())
26 Записывает в _writeFunc значение (Action<CbWriter, T>)WriteMethod.CreateDelegate(typeof(Action<CbWriter, T>))
28 Записывает в WriteNamedMethod значение new DynamicMethod($"WriteNamed_{type.Name}", null, [typeof(CbWriter), typeof(CbFieldName), type])
29 Вызывает CreateNamedEnumWriter(WriteNamedMethod.GetILGenerator())
30 Записывает в _writeNamedFunc значение (Action<CbWriter, CbFieldName, T>)WriteNamedMethod.CreateDelegate(typeof(Action<CbWriter, CbFieldName, T>))
```

<a id="sym-16684"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 44 · method

```
Write(CbWriter writer, T value)
```

AST · строки 44–44

```
44 Результат выражения — _writeFunc(writer, value)
```

<a id="sym-16685"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 46 · method

```
WriteNamed(CbWriter writer, CbFieldName name, T value)
```

AST · строки 46–46

```
46 Результат выражения — _writeNamedFunc(writer, name, value)
```

<a id="sym-16686"></a>

## CreateEnumReader

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 48 · method

```
CreateEnumReader(ILGenerator generator)
```

AST · строки 48–53

```
50 Вызывает generator.Emit(OpCodes.Ldarg_0)
51 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbField>(x => x.AsInt32()), null)
52 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-16687"></a>

## CreateEnumWriter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 55 · method

```
CreateEnumWriter(ILGenerator generator)
```

AST · строки 55–69

```
57 Вызывает generator.Emit(OpCodes.Ldarg_1)
59 Объявляет — Label skipLabel = generator.DefineLabel();
60 Вызывает generator.Emit(OpCodes.Brfalse, skipLabel)
62 Вызывает generator.Emit(OpCodes.Ldarg_0)
63 Вызывает generator.Emit(OpCodes.Ldarg_1)
64 Вызывает generator.Emit(OpCodes.Conv_I8)
65 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbWriter>(x => x.WriteIntegerValue(0L)), null)
67 Вызывает generator.MarkLabel(skipLabel)
68 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-16688"></a>

## CreateNamedEnumWriter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 71 · method

```
CreateNamedEnumWriter(ILGenerator generator)
```

AST · строки 71–86

```
73 Вызывает generator.Emit(OpCodes.Ldarg_2)
75 Объявляет — Label skipLabel = generator.DefineLabel();
76 Вызывает generator.Emit(OpCodes.Brfalse, skipLabel)
78 Вызывает generator.Emit(OpCodes.Ldarg_0)
79 Вызывает generator.Emit(OpCodes.Ldarg_1)
80 Вызывает generator.Emit(OpCodes.Ldarg_2)
81 Вызывает generator.Emit(OpCodes.Conv_I8)
82 Вызывает generator.EmitCall(OpCodes.Call, GetMethodInfo<CbWriter>(x => x.WriteInteger(default, 0L)), null)
84 Вызывает generator.MarkLabel(skipLabel)
85 Вызывает generator.Emit(OpCodes.Ret)
```

<a id="sym-16689"></a>

## GetMethodInfo

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 88 · method

```
GetMethodInfo(Expression<Action<TArg>> expr)
```

AST · строки 88–91

```
90 Возвращает ((MethodCallExpression)expr.Body).Method
```

<a id="sym-16690"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbEnumConverter.cs, строка 96 · method

```
CreateConverter(Type type)
```

AST · строки 96–105

```
98 Объявляет — CbConverter? converter = null;
99 Если type.IsEnum
101   Объявляет — Type converterType = typeof(CbEnumConverter<>).MakeGenericType(type);
102   Записывает в converter значение (CbConverter?)Activator.CreateInstance(converterType)
104 Возвращает converter
```

<a id="sym-16691"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbFieldConverter.cs, строка 11 · method

```
Read(CbField field)
```

AST · строки 11–14

```
13 Возвращает field
```

<a id="sym-16692"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbFieldConverter.cs, строка 17 · method

```
Write(CbWriter writer, CbField field)
```

AST · строки 17–20

```
19 Вызывает writer.WriteFieldValue(field)
```

<a id="sym-16693"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbFieldConverter.cs, строка 23 · method

```
WriteNamed(CbWriter writer, CbFieldName name, CbField value)
```

AST · строки 23–26

```
25 Вызывает writer.WriteField(name, value)
```

<a id="sym-16694"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbFieldConverter.cs, строка 35 · method

```
Read(CbField field)
```

AST · строки 35–38

```
37 Возвращает field.AsObject()
```

<a id="sym-16695"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbFieldConverter.cs, строка 41 · method

```
Write(CbWriter writer, CbObject obj)
```

AST · строки 41–44

```
43 Вызывает writer.WriteFieldValue(obj.AsField())
```

<a id="sym-16696"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbFieldConverter.cs, строка 47 · method

```
WriteNamed(CbWriter writer, CbFieldName name, CbObject obj)
```

AST · строки 47–50

```
49 Вызывает writer.WriteField(name, obj.AsField())
```

<a id="sym-16697"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 16 · method

```
Read(CbField field)
```

AST · строки 16–31

```
18 Если field.IsNull()
20   Возвращает null!
23 Иначе
24   Объявляет — List<T> list = [];
25   Перебор — foreach (CbField elementField in field)
27     Вызывает list.Add(CbSerializer.Deserialize<T>(elementField))
29   Возвращает list
```

<a id="sym-16698"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 34 · method

```
Write(CbWriter writer, List<T> list)
```

AST · строки 34–49

```
36 Если list == null
38   Вызывает writer.WriteNullValue()
41 Иначе
42   Вызывает writer.BeginArray()
43   Перебор — foreach (T element in list)
45     Вызывает CbSerializer.Serialize<T>(writer, element)
47   Вызывает writer.EndArray()
```

<a id="sym-16699"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 52 · method

```
WriteNamed(CbWriter writer, CbFieldName name, List<T> list)
```

AST · строки 52–67

```
54 Если list == null
56   Вызывает writer.WriteNull(name)
59 Иначе
60   Вызывает writer.BeginArray(name)
61   Перебор — foreach (T element in list)
63     Вызывает CbSerializer.Serialize<T>(writer, element)
65   Вызывает writer.EndArray()
```

<a id="sym-16700"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 77 · method

```
Read(CbField field)
```

AST · строки 77–92

```
79 Если field.IsNull()
81   Возвращает null!
84 Иначе
85   Объявляет — List<T> list = [];
86   Перебор — foreach (CbField elementField in field)
88     Вызывает list.Add(CbSerializer.Deserialize<T>(elementField))
90   Возвращает list
```

<a id="sym-16701"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 95 · method

```
Write(CbWriter writer, List<T> list)
```

AST · строки 95–110

```
97 Если list == null
99   Вызывает writer.WriteNullValue()
102 Иначе
103   Вызывает writer.BeginUniformArray(CbFieldType.Object)
104   Перебор — foreach (T element in list)
106     Вызывает CbSerializer.Serialize<T>(writer, element)
108   Вызывает writer.EndUniformArray()
```

<a id="sym-16702"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 113 · method

```
WriteNamed(CbWriter writer, CbFieldName name, List<T> list)
```

AST · строки 113–128

```
115 Если list == null
117   Вызывает writer.WriteNull(name)
120 Иначе
121   Вызывает writer.BeginUniformArray(name, CbFieldType.Object)
122   Перебор — foreach (T element in list)
124     Вызывает CbSerializer.Serialize<T>(writer, element)
126   Вызывает writer.EndUniformArray()
```

<a id="sym-16703"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 137 · method

```
Read(CbField field)
```

AST · строки 137–145

```
139 Объявляет — List<Utf8String> list = [];
140 Перебор — foreach (CbField elementField in field)
142   Вызывает list.Add(elementField.AsUtf8String())
144 Возвращает list
```

<a id="sym-16704"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 148 · method

```
Write(CbWriter writer, List<Utf8String> list)
```

AST · строки 148–156

```
150 Вызывает writer.BeginUniformArray(CbFieldType.String)
151 Перебор — foreach (Utf8String str in list)
153   Вызывает writer.WriteUtf8StringValue(str)
155 Вызывает writer.EndUniformArray()
```

<a id="sym-16705"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 159 · method

```
WriteNamed(CbWriter writer, CbFieldName name, List<Utf8String> list)
```

AST · строки 159–170

```
161 Если list.Count > 0
163   Вызывает writer.BeginUniformArray(name, CbFieldType.String)
164   Перебор — foreach (Utf8String str in list)
166     Вызывает writer.WriteUtf8StringValue(str)
168   Вызывает writer.EndUniformArray()
```

<a id="sym-16706"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbListConverter.cs, строка 179 · method

```
CreateConverter(Type type)
```

AST · строки 179–194

```
181 Если type.IsGenericType && type.GetGenericTypeDefinition() == typeof(List<>)
183   Если type.GenericTypeArguments[0] == typeof(Utf8String)
185     Возвращает new CbStringListConverter()
188   Иначе
189     Объявляет — Type converterType = typeof(CbListConverter<>).MakeGenericType(type.GenericTypeArguments);
190     Возвращает (CbConverter)Activator.CreateInstance(converterType)!
193 Возвращает null
```

<a id="sym-16707"></a>

## Read

Source/Programs/Shared/EpicGames.Serialization/Converters/CbNullableConverter.cs, строка 14 · method

```
Read(CbField field)
```

AST · строки 14–17

```
16 Возвращает CbSerializer.Deserialize<T>(field)
```

<a id="sym-16708"></a>

## Write

Source/Programs/Shared/EpicGames.Serialization/Converters/CbNullableConverter.cs, строка 20 · method

```
Write(CbWriter writer, T? nullable)
```

AST · строки 20–26

```
22 Если nullable.HasValue
24   Вызывает CbSerializer.Serialize<T>(writer, nullable.Value)
```

<a id="sym-16709"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Serialization/Converters/CbNullableConverter.cs, строка 29 · method

```
WriteNamed(CbWriter writer, CbFieldName name, T? nullable)
```

AST · строки 29–35

```
31 Если nullable.HasValue
33   Вызывает CbSerializer.Serialize<T>(writer, name, nullable.Value)
```

<a id="sym-16710"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbNullableConverter.cs, строка 44 · method

```
CreateConverter(Type type)
```

AST · строки 44–52

```
46 Если type.IsGenericType && type.GetGenericTypeDefinition() == typeof(Nullable<>)
48   Объявляет — Type converterType = typeof(CbNullableConverter<>).MakeGenericType(type.GenericTypeArguments);
49   Возвращает (CbConverter)Activator.CreateInstance(converterType)!
51 Возвращает null
```

<a id="sym-16711"></a>

## CbPrimitiveConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbPrimitiveConverter.cs, строка 9 · method

```
CbPrimitiveConverter(Expression<Func<CbField, T>> read, Expression<Action<CbWriter, T>> write, Expression<Action<CbWriter, CbFieldName, T>> writeNamed)
```

Границы Ctags с фрагментами · строки 9–25

```
11 Объявляет — public MethodInfo ReadMethod
11 Операция — { get; } = ((MethodCallExpression)read.Body).Method
12 Объявляет — public Func<CbField, T> ReadFunc
12 Вызывает { get; } = read.Compile()
14 Объявляет — public MethodInfo WriteMethod
14 Операция — { get; } = ((MethodCallExpression)write.Body).Method
15 Объявляет — public Action<CbWriter, T> WriteFunc
15 Вызывает { get; } = write.Compile()
17 Объявляет — public MethodInfo WriteNamedMethod
17 Операция — { get; } = ((MethodCallExpression)writeNamed.Body).Method
18 Объявляет — public Action<CbWriter, CbFieldName, T> WriteNamedFunc
18 Вызывает { get; } = writeNamed.Compile()
20 Вложенное определение — public override T Read(CbField field) => ReadFunc(field);
22 Вложенное определение — public override void Write(CbWriter writer, T value) => WriteFunc(writer, value);
24 Вложенное определение — public override void WriteNamed(CbWriter writer, CbFieldName name, T value) => WriteNamedFunc(writer, name, value);
```

<a id="sym-16712"></a>

## CbStringConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbStringConverter.cs, строка 8 · method

```
CbStringConverter(TypeConverter typeConverter)
```

Границы Ctags · строки 8–24

```
10 Вложенное определение — public override T Read(CbField field)
15 Вложенное определение — public override void WriteNamed(CbWriter writer, CbFieldName name, T value)
20 Вложенное определение — public override void Write(CbWriter writer, T value)
```

<a id="sym-16713"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Serialization/Converters/CbStringConverter.cs, строка 28 · method

```
CreateConverter(Type type)
```

AST · строки 28–38

```
30 Объявляет — TypeConverter? frameworkTypeConverter = TypeDescriptor.GetConverter(type);
31 Если frameworkTypeConverter == null || !frameworkTypeConverter.CanConvertFrom(typeof(string)) || !frameworkTypeConverter.CanConvertTo(typeof(string))
33   Возвращает null
36 Объявляет — Type converterType = typeof(CbStringConverter<>).MakeGenericType(type);
37 Возвращает (CbConverter)Activator.CreateInstance(converterType, frameworkTypeConverter)!
```

<a id="sym-16714"></a>

## ReadAsCompactBinaryAsync

Source/Programs/Shared/EpicGames.Serialization/HttpExtensions.cs, строка 21 · method

```
ReadAsCompactBinaryAsync(this HttpContent content)
```

AST · строки 21–26

```
23 Объявляет — await using Stream s = await content.ReadAsStreamAsync();
24 Объявляет — byte[] b = await s.ReadAllBytesAsync();
25 Возвращает CbSerializer.Deserialize<T>(b)
```

<a id="sym-16715"></a>

## Block

Source/Programs/Shared/EpicGames.Slack/Block.cs, строка 33 · method

```
Block(string type)
```

Границы Ctags · строки 33–36

```
35 Записывает в Type значение type
```

<a id="sym-16716"></a>

## Read

Source/Programs/Shared/EpicGames.Slack/Block.cs, строка 55 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 55–58

```
57 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16717"></a>

## Write

Source/Programs/Shared/EpicGames.Slack/Block.cs, строка 60 · method

```
Write(Utf8JsonWriter writer, Block value, JsonSerializerOptions options)
```

AST · строки 60–63

```
62 Вызывает JsonSerializer.Serialize(writer, (object)value, value.GetType(), options)
```

<a id="sym-16718"></a>

## ActionsBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/ActionsBlock.cs, строка 23 · method

```
ActionsBlock()
```

Границы Ctags · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-16719"></a>

## AddActions

Source/Programs/Shared/EpicGames.Slack/Blocks/ActionsBlock.cs, строка 37 · method

```
AddActions(this ISlackBlockContainer container)
```

AST · строки 37–42

```
39 Объявляет — ActionsBlock block = new();
40 Вызывает container.Blocks.Add(block)
41 Возвращает block
```

<a id="sym-16720"></a>

## AddActions

Source/Programs/Shared/EpicGames.Slack/Blocks/ActionsBlock.cs, строка 49 · method

```
AddActions(this ISlackBlockContainer container, Action<ActionsBlock> configure)
```

AST · строки 49–54

```
51 Объявляет — ActionsBlock block = new();
52 Вызывает configure(block)
53 Вызывает container.Blocks.Add(block)
```

<a id="sym-16721"></a>

## ContextBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/ContextBlock.cs, строка 24 · method

```
ContextBlock()
```

Границы Ctags · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-16722"></a>

## AddContext

Source/Programs/Shared/EpicGames.Slack/Blocks/ContextBlock.cs, строка 39 · method

```
AddContext(this ISlackBlockContainer container, Action<ContextBlock> configure)
```

AST · строки 39–44

```
41 Объявляет — ContextBlock block = new();
42 Вызывает configure(block)
43 Вызывает container.Blocks.Add(block)
```

<a id="sym-16723"></a>

## AddContext

Source/Programs/Shared/EpicGames.Slack/Blocks/ContextBlock.cs, строка 51 · method

```
AddContext(this ISlackBlockContainer container, TextObject text)
```

AST · строки 51–57

```
53 Объявляет — ContextBlock block = new();
54 Вызывает block.Elements.Add(text)
55 Вызывает container.Blocks.Add(block)
56 Возвращает block
```

<a id="sym-16724"></a>

## DividerBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/DividerBlock.cs, строка 13 · method

```
DividerBlock()
```

Границы Ctags · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-16725"></a>

## AddDivider

Source/Programs/Shared/EpicGames.Slack/Blocks/DividerBlock.cs, строка 27 · method

```
AddDivider(this ISlackBlockContainer container)
```

AST · строки 27–31

```
29 Объявляет — DividerBlock block = new();
30 Вызывает container.Blocks.Add(block)
```

<a id="sym-16726"></a>

## HeaderBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/HeaderBlock.cs, строка 23 · method

```
HeaderBlock(PlainTextObject text)
```

Границы Ctags · строки 23–26

```
25 Записывает в Text значение text
```

<a id="sym-16727"></a>

## HeaderBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/HeaderBlock.cs, строка 32 · method

```
HeaderBlock(string text)
```

Границы Ctags · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-16728"></a>

## AddHeader

Source/Programs/Shared/EpicGames.Slack/Blocks/HeaderBlock.cs, строка 47 · method

```
AddHeader(this ISlackBlockContainer container, PlainTextObject text)
```

AST · строки 47–51

```
49 Объявляет — HeaderBlock block = new(text);
50 Вызывает container.Blocks.Add(block)
```

<a id="sym-16729"></a>

## AddHeader

Source/Programs/Shared/EpicGames.Slack/Blocks/HeaderBlock.cs, строка 59 · method

```
AddHeader(this ISlackBlockContainer container, string text, bool? emoji)
```

AST · строки 59–59

```
59 Результат выражения — AddHeader(container, new PlainTextObject(text, emoji))
```

<a id="sym-16730"></a>

## ImageBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/ImageBlock.cs, строка 35 · method

```
ImageBlock(Uri imageUrl, string altText, PlainTextObject? title = null)
```

Границы Ctags · строки 35–40

```
37 Записывает в ImageUrl значение imageUrl
38 Записывает в AltText значение altText
39 Записывает в Title значение title
```

<a id="sym-16731"></a>

## AddImage

Source/Programs/Shared/EpicGames.Slack/Blocks/ImageBlock.cs, строка 51 · method

```
AddImage(this ISlackBlockContainer container, Uri imageUrl, string altText, PlainTextObject? title = null)
```

AST · строки 51–55

```
53 Объявляет — ImageBlock block = new(imageUrl, altText, title);
54 Вызывает container.Blocks.Add(block)
```

<a id="sym-16732"></a>

## InputBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/InputBlock.cs, строка 46 · method

```
InputBlock(PlainTextObject label, Element element)
```

Границы Ctags · строки 46–50

```
48 Записывает в Label значение label
49 Записывает в Element значение element
```

<a id="sym-16733"></a>

## AddInput

Source/Programs/Shared/EpicGames.Slack/Blocks/InputBlock.cs, строка 61 · method

```
AddInput(this ISlackBlockContainer container, PlainTextObject label, Element element)
```

AST · строки 61–66

```
63 Объявляет — InputBlock block = new(label, element);
64 Вызывает container.Blocks.Add(block)
65 Возвращает block
```

<a id="sym-16734"></a>

## MarkdownBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/MarkdownBlock.cs, строка 22 · method

```
MarkdownBlock(string text)
```

Границы Ctags · строки 22–25

```
24 Записывает в Text значение text
```

<a id="sym-16735"></a>

## AddMarkdown

Source/Programs/Shared/EpicGames.Slack/Blocks/MarkdownBlock.cs, строка 38 · method

```
AddMarkdown(this ISlackBlockContainer container, string text)
```

AST · строки 38–42

```
40 Объявляет — MarkdownBlock block = new(text);
41 Вызывает container.Blocks.Add(block)
```

<a id="sym-16736"></a>

## SectionBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/SectionBlock.cs, строка 38 · method

```
SectionBlock(TextObject text, Element? accessory = null)
```

Границы Ctags · строки 38–42

```
40 Записывает в Text значение text
41 Записывает в Accessory значение accessory
```

<a id="sym-16737"></a>

## SectionBlock

Source/Programs/Shared/EpicGames.Slack/Blocks/SectionBlock.cs, строка 49 · method

```
SectionBlock(List<TextObject> fields, Element? accessory = null)
```

Границы Ctags · строки 49–53

```
51 Записывает в Fields значение fields
52 Записывает в Accessory значение accessory
```

<a id="sym-16738"></a>

## AddSection

Source/Programs/Shared/EpicGames.Slack/Blocks/SectionBlock.cs, строка 66 · method

```
AddSection(this ISlackBlockContainer container, TextObject text)
```

AST · строки 66–70

```
68 Объявляет — SectionBlock block = new(text);
69 Вызывает container.Blocks.Add(block)
```

<a id="sym-16739"></a>

## AddSection

Source/Programs/Shared/EpicGames.Slack/Blocks/SectionBlock.cs, строка 77 · method

```
AddSection(this ISlackBlockContainer container, List<TextObject> fields)
```

AST · строки 77–81

```
79 Объявляет — SectionBlock block = new(fields);
80 Вызывает container.Blocks.Add(block)
```

<a id="sym-16740"></a>

## Element

Source/Programs/Shared/EpicGames.Slack/Element.cs, строка 26 · method

```
Element(string type)
```

Границы Ctags · строки 26–29

```
28 Записывает в Type значение type
```

<a id="sym-16741"></a>

## Read

Source/Programs/Shared/EpicGames.Slack/Element.cs, строка 48 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 48–51

```
50 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16742"></a>

## Write

Source/Programs/Shared/EpicGames.Slack/Element.cs, строка 53 · method

```
Write(Utf8JsonWriter writer, Element value, JsonSerializerOptions options)
```

AST · строки 53–56

```
55 Вызывает JsonSerializer.Serialize(writer, (object)value, value.GetType(), options)
```

<a id="sym-16743"></a>

## Read

Source/Programs/Shared/EpicGames.Slack/Elements/ButtonElement.cs, строка 32 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 32–35

```
34 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16744"></a>

## Write

Source/Programs/Shared/EpicGames.Slack/Elements/ButtonElement.cs, строка 37 · method

```
Write(Utf8JsonWriter writer, ButtonStyle value, JsonSerializerOptions options)
```

AST · строки 37–50

```
39 Выбор ветви — switch (value)
40   Операция — { case ButtonStyle.Primary: writer.WriteStringValue("primary"); break; case ButtonStyle.Danger: writer.WriteStringValue("danger"); break; default: throw new InvalidDataContractException(); }
```

<a id="sym-16745"></a>

## ButtonElement

Source/Programs/Shared/EpicGames.Slack/Elements/ButtonElement.cs, строка 98 · method

```
ButtonElement(PlainTextObject text, Uri? url = null, string? actionId = null, string? value = null, ButtonStyle? style = null)
```

Границы Ctags · строки 98–106

```
101 Записывает в Text значение text
102 Записывает в Url значение url
103 Записывает в Value значение value
104 Записывает в ActionId значение actionId
105 Записывает в Style значение style
```

<a id="sym-16746"></a>

## AddButton

Source/Programs/Shared/EpicGames.Slack/Elements/ButtonElement.cs, строка 117 · method

```
AddButton(this ISlackElementContainer list, string text, Uri? url = null, string? actionId = null, string? value = null, ButtonStyle? style = null)
```

AST · строки 117–122

```
119 Объявляет — ButtonElement button = new(text, url, actionId, value, style);
120 Вызывает list.Elements.Add(button)
121 Возвращает list
```

<a id="sym-16747"></a>

## CheckboxGroupElement

Source/Programs/Shared/EpicGames.Slack/Elements/CheckboxGroupElement.cs, строка 47 · method

```
CheckboxGroupElement(string actionId, List<SlackOption> options)
```

Границы Ctags · строки 47–52

```
50 Записывает в ActionId значение actionId
51 Вызывает Options.AddRange(options)
```

<a id="sym-16748"></a>

## DatePickerElement

Source/Programs/Shared/EpicGames.Slack/Elements/DatePickerElement.cs, строка 46 · method

```
DatePickerElement(string actionId)
```

Границы Ctags · строки 46–50

```
49 Записывает в ActionId значение actionId
```

<a id="sym-16749"></a>

## OverflowMenuElement

Source/Programs/Shared/EpicGames.Slack/Elements/OverflowMenuElement.cs, строка 39 · method

```
OverflowMenuElement(string actionId, List<SlackOption> options, SlackConfirm? confirm = null)
```

Границы Ctags · строки 39–45

```
42 Записывает в ActionId значение actionId
43 Вызывает Options.AddRange(options)
44 Записывает в Confirm значение confirm
```

<a id="sym-16750"></a>

## PlainTextInputElement

Source/Programs/Shared/EpicGames.Slack/Elements/PlainTextInputElement.cs, строка 58 · method

```
PlainTextInputElement(string actionId, PlainTextObject? placeholder = null, string? initialValue = null, bool multiLine = false)
```

Границы Ctags · строки 58–65

```
61 Записывает в ActionId значение actionId
62 Записывает в Placeholder значение placeholder
63 Записывает в InitialValue значение initialValue
64 Записывает в MultiLine значение multiLine
```

<a id="sym-16751"></a>

## RadioButtonGroupElement

Source/Programs/Shared/EpicGames.Slack/Elements/RadioButtonGroupElement.cs, строка 47 · method

```
RadioButtonGroupElement(string actionId, List<SlackOption> options)
```

Границы Ctags · строки 47–52

```
50 Записывает в ActionId значение actionId
51 Вызывает Options.AddRange(options)
```

<a id="sym-16752"></a>

## SelectMenuElement

Source/Programs/Shared/EpicGames.Slack/Elements/SelectMenuElement.cs, строка 24 · method

```
SelectMenuElement(string type, string actionId)
```

Границы Ctags · строки 24–27

```
26 Записывает в ActionId значение actionId
```

<a id="sym-16753"></a>

## StaticSelectMenuElement

Source/Programs/Shared/EpicGames.Slack/Elements/SelectMenuElement.cs, строка 76 · method

```
StaticSelectMenuElement(string actionId, PlainTextObject placeholder, List<SlackOption> options)
```

Границы Ctags · строки 76–81

```
79 Записывает в Placeholder значение placeholder
80 Записывает в Options значение [.. options]
```

<a id="sym-16754"></a>

## StaticSelectMenuElement

Source/Programs/Shared/EpicGames.Slack/Elements/SelectMenuElement.cs, строка 86 · method

```
StaticSelectMenuElement(string actionId, PlainTextObject placeholder, List<SlackOptionGroup> optionGroups)
```

Границы Ctags · строки 86–91

```
89 Записывает в Placeholder значение placeholder
90 Записывает в OptionGroups значение [.. optionGroups]
```

<a id="sym-16755"></a>

## TextObject

Source/Programs/Shared/EpicGames.Slack/Elements/TextObject.cs, строка 28 · method

```
TextObject(string text)
```

Границы Ctags · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-16756"></a>

## TextObject

Source/Programs/Shared/EpicGames.Slack/Elements/TextObject.cs, строка 35 · method

```
TextObject(string type, string text, bool? emoji)
```

Границы Ctags · строки 35–39

```
37 Записывает в Text значение text
38 Записывает в Emoji значение emoji
```

<a id="sym-16757"></a>

## operator TextObject

Source/Programs/Shared/EpicGames.Slack/Elements/TextObject.cs, строка 44 · method

```
operator TextObject(string text)
```

Комментарий исходника

```
<summary>
Implicit conversion from a regular string
</summary>
```

<a id="sym-16758"></a>

## PlainTextObject

Source/Programs/Shared/EpicGames.Slack/Elements/TextObject.cs, строка 55 · method

```
PlainTextObject(string text, bool? emoji = null)
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-16759"></a>

## operator PlainTextObject

Source/Programs/Shared/EpicGames.Slack/Elements/TextObject.cs, строка 62 · method

```
operator PlainTextObject(string text)
```

Комментарий исходника

```
<summary>
Implicit conversion from a regular string
</summary>
```

<a id="sym-16760"></a>

## TimePickerElement

Source/Programs/Shared/EpicGames.Slack/Elements/TimePickerElement.cs, строка 46 · method

```
TimePickerElement(string actionId)
```

Границы Ctags · строки 46–50

```
49 Записывает в ActionId значение actionId
```

<a id="sym-16761"></a>

## operator SlackMessage

Source/Programs/Shared/EpicGames.Slack/SlackAttachment.cs, строка 36 · method

```
operator SlackMessage(SlackAttachment attachment)
```

Границы Ctags · строки 36–41

```
38 Объявляет — SlackMessage message = new();
39 Вызывает message.Attachments.Add(attachment)
40 Возвращает message
```

<a id="sym-16762"></a>

## SlackException

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 33 · method

```
SlackException(string code)
```

Границы Ctags · строки 33–36

```
35 Записывает в Code значение code
```

<a id="sym-16763"></a>

## SlackMessageId

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 80 · method

```
SlackMessageId(string channel, string? threadTs, string ts)
```

Границы Ctags · строки 80–85

```
82 Записывает в Channel значение channel
83 Записывает в ThreadTs значение threadTs
84 Записывает в Ts значение ts
```

<a id="sym-16764"></a>

## ToString

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 88 · method

```
ToString()
```

AST · строки 88–88

```
88 Результат выражения — (ThreadTs == null) ? $"{Channel}:{Ts}" : $"{Channel}:{ThreadTs}:{Ts}"
```

<a id="sym-16765"></a>

## SlackClient

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 114 · method

```
SlackClient(HttpClient httpClient, ILogger logger)
```

Границы Ctags · строки 114–119

```
116 Записывает в _httpClient значение httpClient
117 Записывает в _serializerOptions значение new JsonSerializerOptions { DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull }
118 Записывает в _logger значение logger
```

<a id="sym-16766"></a>

## Dispose

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 122 · method

```
Dispose()
```

AST · строки 122–125

```
124 Вызывает _httpClient.Dispose()
```

<a id="sym-16767"></a>

## Create

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 133 · method

```
Create(string? slackToken, ILogger logger)
```

AST · строки 133–161

```
136 Объявляет — Polly.Retry.AsyncRetryPolicy<HttpResponseMessage> retryPolicy = HttpPolicyExtensions .HandleTransientHttpError() .OrResult(r => r.StatusCode == HttpStatusCode.TooManyRequests) .WaitAndRetryAsync( retryCount: 5, sleepDurationProvider: (retryAttempt, outcome, context) => { if (outcome.Result?.Headers.RetryAfter?.Delta.HasValue == true) { return outcome.Result.Headers.RetryAfter.Delta.Value; } return TimeSpan.FromSeconds(15); }, onRetryAsync: (outcome, timespan, retryCount, context) => { logger.LogInformation("Slack HTTP request to {Uri} was rate limited. Retry {RetryCount}/5. Waiting {WaitTime}s...", outcome.Result.RequestMessage?.RequestUri, retryCount, (int)timespan.TotalSeconds); return Task.CompletedTask; } );
157 Объявляет — PolicyHttpMessageHandler pollyHandler = new(retryPolicy) { InnerHandler = new HttpClientHandler() };
158 Объявляет — HttpClient httpClient = new(pollyHandler, true);
159 Вызывает httpClient.DefaultRequestHeaders.Add("Authorization", $"Bearer {slackToken ?? ""}")
160 Возвращает new SlackClient(httpClient, logger)
```

<a id="sym-16768"></a>

## PostMessageAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 281 · method

```
PostMessageAsync(string recipient, SlackMessage message, CancellationToken cancellationToken = default)
```

AST · строки 281–284

```
283 Возвращает await PostOrUpdateMessageAsync(recipient, null, null, message, false, cancellationToken)
```

<a id="sym-16769"></a>

## PostMessageToThreadAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 293 · method

```
PostMessageToThreadAsync(SlackMessageId threadId, SlackMessage message, CancellationToken cancellationToken = default)
```

AST · строки 293–296

```
295 Возвращает PostMessageToThreadAsync(threadId, message, false, cancellationToken)
```

<a id="sym-16770"></a>

## PostMessageToThreadAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 306 · method

```
PostMessageToThreadAsync(SlackMessageId threadId, SlackMessage message, bool replyBroadcast, CancellationToken cancellationToken = default)
```

AST · строки 306–309

```
308 Возвращает await PostOrUpdateMessageAsync(threadId.Channel, null, threadId.Ts, message, replyBroadcast, cancellationToken)
```

<a id="sym-16771"></a>

## UpdateMessageAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 317 · method

```
UpdateMessageAsync(SlackMessageId id, SlackMessage message, CancellationToken cancellationToken = default)
```

AST · строки 317–320

```
319 Возвращает UpdateMessageAsync(id, message, false, cancellationToken)
```

<a id="sym-16772"></a>

## UpdateMessageAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 329 · method

```
UpdateMessageAsync(SlackMessageId id, SlackMessage message, bool replyBroadcast = false, CancellationToken cancellationToken = default)
```

AST · строки 329–332

```
331 Операция — await PostOrUpdateMessageAsync(id.Channel, id.Ts, id.ThreadTs, message, replyBroadcast, cancellationToken)
```

<a id="sym-16773"></a>

## PostOrUpdateMessageAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 334 · method

```
PostOrUpdateMessageAsync(string recipient, string? ts, string? threadTs, SlackMessage message, bool replyBroadcast, CancellationToken cancellationToken)
```

AST · строки 334–368

```
336 Объявляет — PostMessageRequest request = new();
337 Записывает в request.Channel значение recipient
338 Записывает в request.Ts значение String.IsNullOrEmpty(ts) ? null : ts
339 Записывает в request.ThreadTs значение String.IsNullOrEmpty(threadTs) ? null : threadTs
340 Записывает в request.Text значение message.Text
341 Записывает в request.Blocks значение message.Blocks
342 Записывает в request.Markdown значение message.Markdown
344 Если replyBroadcast
346   Записывает в request.ReplyBroadcast значение replyBroadcast
348 Если message.Attachments.Count > 0
350   Записывает в request.Attachments значение message.Attachments
352 Если !message.UnfurlLinks
354   Записывает в request.UnfurlLinks значение false
356 Если !message.UnfurlMedia
358   Записывает в request.UnfurlMedia значение false
361 Объявляет — PostMessageResponse response = await SendRequestAsync<PostMessageResponse>(ts == null ? PostMessageUrl : UpdateMessageUrl, request, cancellationToken);
362 Если !response.Ok || response.Ts == null
364   Выбрасывает исключение — throw new SlackException(response.Error ?? "unknown");
367 Возвращает new SlackMessageId(response.Channel ?? recipient, threadTs, response.Ts)
```

<a id="sym-16774"></a>

## GetPermalinkAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 394 · method

```
GetPermalinkAsync(SlackMessageId id, CancellationToken cancellationToken = default)
```

AST · строки 394–406

```
396 Объявляет — string requestUrl = $"{GetPermalinkUrl}?channel={id.Channel}&message_ts={id.Ts}";
397 Область использования — using (HttpRequestMessage sendMessageRequest = new(HttpMethod.Get, requestUrl))
399   Объявляет — GetPermalinkResponse response = await SendRequestAsync<GetPermalinkResponse>(sendMessageRequest, "", cancellationToken);
400   Если !response.Ok || response.Permalink == null
402     Выбрасывает исключение — throw new SlackException(response.Error ?? "unknown");
404   Возвращает response.Permalink
```

<a id="sym-16775"></a>

## AddReactionAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 443 · method

```
AddReactionAsync(SlackMessageId messageId, string name, CancellationToken cancellationToken = default)
```

AST · строки 443–451

```
445 Объявляет — ReactionMessage message = new();
446 Записывает в message.Channel значение messageId.Channel
447 Записывает в message.Ts значение messageId.Ts
448 Записывает в message.Name значение name
450 Операция — await SendRequestAsync<SlackResponse>(AddReactionUrl, message, GetReactionErrorBehavior, cancellationToken)
```

<a id="sym-16776"></a>

## RemoveReactionAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 459 · method

```
RemoveReactionAsync(SlackMessageId messageId, string name, CancellationToken cancellationToken = default)
```

AST · строки 459–467

```
461 Объявляет — ReactionMessage message = new();
462 Записывает в message.Channel значение messageId.Channel
463 Записывает в message.Ts значение messageId.Ts
464 Записывает в message.Name значение name
466 Операция — await SendRequestAsync<SlackResponse>(RemoveReactionUrl, message, GetReactionErrorBehavior, cancellationToken)
```

<a id="sym-16777"></a>

## InviteUserAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 509 · method

```
InviteUserAsync(string channel, string userId, CancellationToken cancellationToken = default)
```

AST · строки 509–509

```
509 Результат выражения — InviteUsersAsync(channel, [userId], cancellationToken)
```

<a id="sym-16778"></a>

## InviteUsersAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 517 · method

```
InviteUsersAsync(string channel, IEnumerable<string> userIds, CancellationToken cancellationToken = default)
```

AST · строки 517–524

```
519 Объявляет — InviteMessage message = new();
520 Записывает в message.Channel значение channel
521 Записывает в message.Users значение String.Join(",", userIds)
523 Операция — await SendRequestAsync<SlackResponse>(ConversationsInviteUrl, message, cancellationToken)
```

<a id="sym-16779"></a>

## TryInviteUsersAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 532 · method

```
TryInviteUsersAsync(string channel, IEnumerable<string> userIds, CancellationToken cancellationToken = default)
```

AST · строки 532–541

```
534 Объявляет — InviteMessage message = new();
535 Записывает в message.Channel значение channel
536 Записывает в message.Users значение String.Join(",", userIds)
538 Вложенное определение — static SlackErrorBehavior IgnoreAllErrors(SlackResponse response) => SlackErrorBehavior.Ignore;
539 Объявляет — SlackResponse response = await SendRequestAsync<SlackResponse>(ConversationsInviteUrl, message, IgnoreAllErrors, cancellationToken);
540 Возвращает response.Ok ? null : response.Error
```

<a id="sym-16780"></a>

## AdminInviteUsersAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 551 · method

```
AdminInviteUsersAsync(string channel, IEnumerable<string> userIds, CancellationToken cancellationToken = default)
```

AST · строки 551–556

```
553 Объявляет — object message = new { channel_id = channel, user_ids = String.Join(",", userIds) };
555 Операция — await SendRequestAsync<SlackResponse>(AdminConversationsInviteUrl, message, cancellationToken)
```

<a id="sym-16781"></a>

## OpenDirectMessageAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 564 · method

```
OpenDirectMessageAsync(IEnumerable<string> userIds, CancellationToken cancellationToken = default)
```

AST · строки 564–576

```
566 Объявляет — OpenDirectMessage message = new();
567 Записывает в message.Users значение String.Join(",", userIds)
569 Объявляет — GetChannelResponse response = await SendRequestAsync<GetChannelResponse>(ConversationsOpenUrl, message, cancellationToken);
570 Если response.Channel is null
572   Возвращает null
575 Возвращает response.Channel.Id
```

<a id="sym-16782"></a>

## GetUserAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 597 · method

```
GetUserAsync(string userId, CancellationToken cancellationToken = default)
```

AST · строки 597–606

```
599 Объявляет — using HttpRequestMessage request = new (HttpMethod.Post, $"{UsersInfoUrl}?user={userId}");
600 Объявляет — UserResponse response = await SendRequestAsync<UserResponse>(request, "", cancellationToken);
601 Если !response.Ok || response.User == null
603   Выбрасывает исключение — throw new SlackException(response.Error ?? "unknown");
605 Возвращает response.User
```

<a id="sym-16783"></a>

## FindUserByEmailAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 614 · method

```
FindUserByEmailAsync(string email, CancellationToken cancellationToken = default)
```

AST · строки 614–627

```
616 Защищённый блок — try
618   Объявляет — using HttpRequestMessage request = new (HttpMethod.Post, $"{UsersLookupByEmailUrl}?email={email}");
619   Объявляет — UserResponse response = await SendRequestAsync<UserResponse>(request, "", cancellationToken);
620   Возвращает response.User
622   Обработчик исключения — catch (Exception ex)
624     Вызывает _logger.LogWarning(ex, "Failed to get Slack user email {Url} ({Error})", $"{UsersLookupByEmailUrl}?email={email}", ex.Message)
625     Возвращает null
```

<a id="sym-16784"></a>

## OpenViewAsync

Source/Programs/Shared/EpicGames.Slack/SlackClient.cs, строка 650 · method

```
OpenViewAsync(string triggerId, SlackView view, CancellationToken cancellationToken = default)
```

AST · строки 650–656

```
652 Объявляет — ViewsOpenRequest request = new();
653 Записывает в request.TriggerId значение triggerId
654 Записывает в request.View значение view
655 Операция — await SendRequestAsync<PostMessageResponse>(ViewsOpenUrl, request, cancellationToken)
```

<a id="sym-16785"></a>

## SlackConfirm

Source/Programs/Shared/EpicGames.Slack/SlackConfirm.cs, строка 46 · method

```
SlackConfirm(string title, string text, string confirm, string deny, ButtonStyle style = ButtonStyle.Primary)
```

Границы Ctags · строки 46–49

```
48 Пустое тело функции.
```

<a id="sym-16786"></a>

## SlackConfirm

Source/Programs/Shared/EpicGames.Slack/SlackConfirm.cs, строка 54 · method

```
SlackConfirm(string title, TextObject text, string confirm, string deny, ButtonStyle style = ButtonStyle.Primary)
```

Границы Ctags · строки 54–57

```
56 Пустое тело функции.
```

<a id="sym-16787"></a>

## SlackConfirm

Source/Programs/Shared/EpicGames.Slack/SlackConfirm.cs, строка 62 · method

```
SlackConfirm(PlainTextObject title, TextObject text, PlainTextObject confirm, PlainTextObject deny, ButtonStyle style = ButtonStyle.Primary)
```

Границы Ctags · строки 62–69

```
64 Записывает в Title значение title
65 Записывает в Text значение text
66 Записывает в Confirm значение confirm
67 Записывает в Deny значение deny
68 Записывает в Style значение style
```

<a id="sym-16788"></a>

## operator SlackMessage

Source/Programs/Shared/EpicGames.Slack/SlackMessage.cs, строка 46 · method

```
operator SlackMessage(string text)
```

Границы Ctags · строки 46–51

```
48 Объявляет — SlackMessage message = new();
49 Записывает в message.Text значение text
50 Возвращает message
```

<a id="sym-16789"></a>

## SlackOption

Source/Programs/Shared/EpicGames.Slack/SlackOption.cs, строка 43 · method

```
SlackOption()
```

Границы Ctags · строки 43–46

```
45 Пустое тело функции.
```

<a id="sym-16790"></a>

## SlackOption

Source/Programs/Shared/EpicGames.Slack/SlackOption.cs, строка 51 · method

```
SlackOption(TextObject text, string value)
```

Границы Ctags · строки 51–55

```
53 Записывает в Text значение text
54 Записывает в Value значение value
```

<a id="sym-16791"></a>

## SlackOption

Source/Programs/Shared/EpicGames.Slack/SlackOption.cs, строка 60 · method

```
SlackOption(string text, string value)
```

Границы Ctags · строки 60–63

```
62 Пустое тело функции.
```

<a id="sym-16792"></a>

## SlackOptionGroup

Source/Programs/Shared/EpicGames.Slack/SlackOption.cs, строка 84 · method

```
SlackOptionGroup(PlainTextObject label, List<SlackOption> options)
```

Границы Ctags · строки 84–88

```
86 Записывает в Label значение label
87 Вызывает Options.AddRange(options)
```

<a id="sym-16793"></a>

## SlackView

Source/Programs/Shared/EpicGames.Slack/SlackView.cs, строка 92 · method

```
SlackView(PlainTextObject title)
```

Границы Ctags · строки 92–95

```
94 Записывает в Title значение title
```

<a id="sym-16794"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Slack/SlackView.cs, строка 114 · method

```
TryGetValue(string blockId, string actionId, [NotNullWhen(true)] out string? value)
```

AST · строки 114–127

```
116 Объявляет — SlackViewValue? viewValue;
117 Если TryGetValue(blockId, actionId, out viewValue)
119   Записывает в value значение viewValue.Value ?? viewValue.SelectedOption?.Value
120   Возвращает value != null
123 Иначе
124   Записывает в value значение null
125   Возвращает false
```

<a id="sym-16795"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Slack/SlackView.cs, строка 132 · method

```
TryGetValue(string blockId, string actionId, [NotNullWhen(true)] out SlackViewValue? value)
```

AST · строки 132–145

```
134 Объявляет — Dictionary<string, SlackViewValue>? actions;
135 Если Values.TryGetValue(blockId, out actions) && actions.TryGetValue(actionId, out SlackViewValue? viewValue)
137   Записывает в value значение viewValue
138   Возвращает true
141 Иначе
142   Записывает в value значение null
143   Возвращает false
```

<a id="sym-16796"></a>

## EnterScopeEventTimestampDeserialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTest.cs, строка 13 · method

```
EnterScopeEventTimestampDeserialize()
```

AST · строки 13–28

```
16 Объявляет — using MemoryStream ms = new([0x10, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
17 Объявляет — using BinaryReader reader = new(ms);
18 Объявляет — EnterScopeEventTimestamp @event = EnterScopeEventTimestamp.Deserialize(reader);
19 Вызывает Assert.AreEqual((ulong)0x05, @event.Timestamp)
23 Объявляет — using MemoryStream ms = new([0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF]);
24 Объявляет — using BinaryReader reader = new(ms);
25 Объявляет — EnterScopeEventTimestamp @event = EnterScopeEventTimestamp.Deserialize(reader);
26 Вызывает Assert.AreEqual((ulong)0x00_FF_00_00_00_00_00_00, @event.Timestamp)
```

<a id="sym-16797"></a>

## Deserialize_Trace_NewTrace

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 20 · method

```
Deserialize_Trace_NewTrace()
```

AST · строки 20–23

```
22 Вызывает DeserializeAndAssertEventType(_traceNewTraceHex, TraceNewTraceEvent.EventType, 16)
```

<a id="sym-16798"></a>

## Serialize_Trace_NewTrace

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 26 · method

```
Serialize_Trace_NewTrace()
```

AST · строки 26–29

```
28 Вызывает SerializeAndAssertEventType(_traceNewTraceHex, TraceNewTraceEvent.EventType, 16)
```

<a id="sym-16799"></a>

## Deserialize_Trace_ThreadInfo

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 32 · method

```
Deserialize_Trace_ThreadInfo()
```

AST · строки 32–35

```
34 Вызывает DeserializeAndAssertEventType(_traceThreadInfoHex, TraceThreadInfoEvent.EventType, 36)
```

<a id="sym-16800"></a>

## Serialize_Trace_ThreadInfo

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 38 · method

```
Serialize_Trace_ThreadInfo()
```

AST · строки 38–41

```
40 Вызывает SerializeAndAssertEventType(_traceThreadInfoHex, TraceThreadInfoEvent.EventType, 36)
```

<a id="sym-16801"></a>

## Deserialize_Diagnostics_Session2

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 44 · method

```
Deserialize_Diagnostics_Session2()
```

AST · строки 44–47

```
46 Вызывает DeserializeAndAssertEventType(_diagnosticsSession2Hex, DiagnosticsSession2Event.EventType, 34)
```

<a id="sym-16802"></a>

## Serialize_Diagnostics_Session2

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 50 · method

```
Serialize_Diagnostics_Session2()
```

AST · строки 50–53

```
52 Вызывает SerializeAndAssertEventType(_diagnosticsSession2Hex, DiagnosticsSession2Event.EventType, 34)
```

<a id="sym-16803"></a>

## Deserialize_Logging_LogMessage

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 56 · method

```
Deserialize_Logging_LogMessage()
```

AST · строки 56–59

```
58 Вызывает DeserializeAndAssertEventType(_loggingLogMessageHex, LoggingLogMessage.EventType, 26)
```

<a id="sym-16804"></a>

## Serialize_Logging_LogMessage

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 62 · method

```
Serialize_Logging_LogMessage()
```

AST · строки 62–65

```
64 Вызывает SerializeAndAssertEventType(_loggingLogMessageHex, LoggingLogMessage.EventType, 26)
```

<a id="sym-16805"></a>

## DeserializeAndAssertEventType

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 67 · method

```
DeserializeAndAssertEventType(string hexData, EventType expectedType, ushort expectedUid)
```

AST · строки 67–96

```
69 Объявляет — byte[] block = GenericEventTest.HexStringToBytes(hexData);
70 Объявляет — using MemoryStream ms = new(block);
71 Объявляет — using BinaryReader reader = new(ms);
73 Объявляет — TraceImportantEventHeader eventHeader = TraceImportantEventHeader.Deserialize(reader);
74 Вызывает Assert.AreEqual(PredefinedEventUid.NewEvent, eventHeader.Uid)
76 Записывает в (ushort newEventUid, EventType actualType) значение EventType.Deserialize(reader)
77 Вызывает reader.EnsureEntireStreamIsConsumed()
79 Вызывает Assert.AreEqual(expectedUid, actualType.NewEventUid)
80 Вызывает Assert.AreEqual(expectedUid, newEventUid)
81 Вызывает Assert.AreEqual(expectedType.Name, actualType.Name)
82 Вызывает Assert.AreEqual(expectedType.Size, actualType.Size)
83 Вызывает Assert.AreEqual(expectedType.Flags, actualType.Flags)
84 Вызывает Assert.AreEqual(expectedType.Fields.Count, actualType.Fields.Count)
85 Цикл — for (int i = 0; i < expectedType.Fields.Count; i++)
88   Вызывает Assert.AreEqual(expectedType.Fields[i].Offset, actualType.Fields[i].Offset)
89   Вызывает Assert.AreEqual(expectedType.Fields[i].Size, actualType.Fields[i].Size)
90   Вызывает Assert.AreEqual(expectedType.Fields[i].TypeInfo, actualType.Fields[i].TypeInfo)
91   Вызывает Assert.AreEqual(expectedType.Fields[i].Name, actualType.Fields[i].Name)
92   Вызывает Assert.AreEqual(expectedType.Fields[i].NameSize, actualType.Fields[i].NameSize)
95 Возвращает actualType
```

<a id="sym-16806"></a>

## SerializeAndAssertEventType

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/EventTypeTest.cs, строка 98 · method

```
SerializeAndAssertEventType(string expectedHexData, EventType eventType, ushort uid)
```

AST · строки 98–108

```
100 Объявляет — using MemoryStream ms = new();
101 Объявляет — using BinaryWriter writer = new(ms);
102 Объявляет — byte[] expectedData = GenericEventTest.HexStringToBytes(expectedHexData);
103 Объявляет — int expectedEventSize = expectedData.Length;
104 Вызывает Assert.AreEqual(expectedEventSize, eventType.Size)
105 Вызывает eventType.Serialize(uid, writer)
107 Вызывает GenericEventTest.AssertHexString(expectedHexData, ms.ToArray())
```

<a id="sym-16807"></a>

## Deserialize_Memory_MemoryScope

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 29 · method

```
Deserialize_Memory_MemoryScope()
```

AST · строки 29–39

```
31 Объявляет — GenericEvent event1 = DeserializeAndAssertGenericEvent(_memoryMemoryScopeHex1, MemoryMemoryScopeEvent.EventType, false, 18, 45);
32 Вызывает Assert.AreEqual(0x27, event1.GetFields()[0].Int!.Value)
34 Объявляет — GenericEvent event2 = DeserializeAndAssertGenericEvent(_memoryMemoryScopeHex2, MemoryMemoryScopeEvent.EventType, false, 18, 46);
35 Вызывает Assert.AreEqual(0x27, event2.GetFields()[0].Int!.Value)
37 Объявляет — GenericEvent event3 = DeserializeAndAssertGenericEvent(_memoryMemoryScopeHex3, MemoryMemoryScopeEvent.EventType, false, 18, 5832765);
38 Вызывает Assert.AreEqual(0x33, event3.GetFields()[0].Int!.Value)
```

<a id="sym-16808"></a>

## Serialize_Memory_MemoryScope

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 42 · method

```
Serialize_Memory_MemoryScope()
```

AST · строки 42–58

```
44 Вызывает SerializeAndAssertGenericEvent(_memoryMemoryScopeHex1, MemoryMemoryScopeEvent.EventType, false, 18, [ Field.FromInt(0x27), ], 45)
49 Вызывает SerializeAndAssertGenericEvent(_memoryMemoryScopeHex2, MemoryMemoryScopeEvent.EventType, false, 18, [ Field.FromInt(0x27), ], 46)
54 Вызывает SerializeAndAssertGenericEvent(_memoryMemoryScopeHex3, MemoryMemoryScopeEvent.EventType, false, 18, [ Field.FromInt(0x33), ], 5832765)
```

<a id="sym-16809"></a>

## Deserialize_Trace_NewTrace

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 61 · method

```
Deserialize_Trace_NewTrace()
```

AST · строки 61–69

```
63 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_traceNewTraceHex, TraceNewTraceEvent.EventType, true, 16);
64 Объявляет — Field[] fields = @event.GetFields();
65 Вызывает Assert.AreEqual(25582215261913, fields[0].Long!.Value)
66 Вызывает Assert.AreEqual(10000000, fields[1].Long!.Value)
67 Вызывает Assert.AreEqual(21069, fields[2].Int!.Value)
68 Вызывает Assert.AreEqual(8, fields[3].Int!.Value)
```

<a id="sym-16810"></a>

## Serialize_Trace_NewTrace_Generic

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 72 · method

```
Serialize_Trace_NewTrace_Generic()
```

AST · строки 72–81

```
74 Вызывает SerializeAndAssertGenericEvent(_traceNewTraceHex, TraceNewTraceEvent.EventType, true, 16, [ Field.FromLong(25582215261913), Field.FromLong(10000000), Field.FromInt(21069), Field.FromInt(8), ])
```

<a id="sym-16811"></a>

## Serialize_Trace_NewTrace

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 84 · method

```
Serialize_Trace_NewTrace()
```

AST · строки 84–88

```
86 Объявляет — TraceNewTraceEvent @event = new(25582215261913, 10000000, 21069, 8);
87 Вызывает SerializeAndAssertEvent(_traceNewTraceHex, @event, true, 16)
```

<a id="sym-16812"></a>

## Deserialize_Trace_ThreadInfo

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 91 · method

```
Deserialize_Trace_ThreadInfo()
```

AST · строки 91–119

```
94 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_traceThreadInfoHex1, TraceThreadInfoEvent.EventType, true, 36);
95 Объявляет — Field[] fields = @event.GetFields();
96 Вызывает Assert.AreEqual(2, fields[0].Int!.Value)
97 Вызывает Assert.AreEqual(171380, fields[1].Int!.Value)
98 Вызывает Assert.AreEqual(-1, fields[2].Int!.Value)
99 Вызывает Assert.AreEqual("GameThread", fields[3].String!)
103 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_traceThreadInfoHex2, TraceThreadInfoEvent.EventType, true, 36);
104 Объявляет — Field[] fields = @event.GetFields();
105 Вызывает Assert.AreEqual(3, fields[0].Int!.Value)
106 Вызывает Assert.AreEqual(0, fields[1].Int!.Value)
107 Вызывает Assert.AreEqual(2147483647, fields[2].Int!.Value)
108 Вызывает Assert.AreEqual("Trace", fields[3].String!)
112 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_traceThreadInfoHex3, TraceThreadInfoEvent.EventType, true, 36);
113 Объявляет — Field[] fields = @event.GetFields();
114 Вызывает Assert.AreEqual(4, fields[0].Int!.Value)
115 Вызывает Assert.AreEqual(441304, fields[1].Int!.Value)
116 Вызывает Assert.AreEqual(80, fields[2].Int!.Value)
117 Вызывает Assert.AreEqual("Foreground Worker #0", fields[3].String!)
```

<a id="sym-16813"></a>

## Serialize_Trace_ThreadInfo

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 122 · method

```
Serialize_Trace_ThreadInfo()
```

AST · строки 122–138

```
125 Объявляет — TraceThreadInfoEvent @event = new(2, 171380, -1, "GameThread");
126 Вызывает SerializeAndAssertEvent(_traceThreadInfoHex1, @event, true, 36)
130 Объявляет — TraceThreadInfoEvent @event = new(3, 0, 2147483647, "Trace");
131 Вызывает SerializeAndAssertEvent(_traceThreadInfoHex2, @event, true, 36)
135 Объявляет — TraceThreadInfoEvent @event = new(4, 441304, 80, "Foreground Worker #0");
136 Вызывает SerializeAndAssertEvent(_traceThreadInfoHex3, @event, true, 36)
```

<a id="sym-16814"></a>

## Deserialize_Diagnostics_Session2

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 141 · method

```
Deserialize_Diagnostics_Session2()
```

AST · строки 141–153

```
143 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_diagnosticsSession2Hex, DiagnosticsSession2Event.EventType, true, 34);
144 Объявляет — Field[] fields = @event.GetFields();
145 Вызывает Assert.AreEqual("Win64", fields[0].String!)
146 Вызывает Assert.AreEqual("UnrealEditor", fields[1].String!)
147 Вызывает Assert.AreEqual(@" D:\depot\starship-main\QAGame\QAGame.uproject -trace=cpu -game", fields[2].String!)
148 Вызывает Assert.AreEqual("++UE5+Main", fields[3].String!)
149 Вызывает Assert.AreEqual("++UE5+Main-CL-17442524", fields[4].String!)
150 Вызывает Assert.AreEqual(17442524, fields[5].Int!.Value)
151 Вызывает Assert.AreEqual(3, fields[6].Int!.Value)
152 Вызывает Assert.AreEqual(4, fields[7].Int!.Value)
```

<a id="sym-16815"></a>

## Serialize_Diagnostics_Session2_Generic

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 156 · method

```
Serialize_Diagnostics_Session2_Generic()
```

AST · строки 156–169

```
158 Вызывает SerializeAndAssertGenericEvent(_diagnosticsSession2Hex, DiagnosticsSession2Event.EventType, true, 34, [ Field.FromString("Win64"), Field.FromString("UnrealEditor"), Field.FromString(@" D:\depot\starship-main\QAGame\QAGame.uproject -trace=cpu -game"), Field.FromString("++UE5+Main"), Field.FromString("++UE5+Main-CL-17442524"), Field.FromInt(17442524), Field.FromInt(3), Field.FromInt(4) ])
```

<a id="sym-16816"></a>

## Serialize_Diagnostics_Session2

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 172 · method

```
Serialize_Diagnostics_Session2()
```

AST · строки 172–176

```
174 Объявляет — DiagnosticsSession2Event @event = new("Win64", "UnrealEditor", @" D:\depot\starship-main\QAGame\QAGame.uproject -trace=cpu -game", "++UE5+Main", "++UE5+Main-CL-17442524", 17442524, 3, 4);
175 Вызывает SerializeAndAssertEvent(_diagnosticsSession2Hex, @event, true, 34)
```

<a id="sym-16817"></a>

## CpuProfiler_EventSpec_Deserialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 179 · method

```
CpuProfiler_EventSpec_Deserialize()
```

AST · строки 179–184

```
181 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_cpuProfilerEventSpecHex, CpuProfilerEventSpecEvent.EventType, true, 33);
182 Вызывает Assert.AreEqual(9524, @event.GetFields()[0].Int!.Value)
183 Вызывает Assert.AreEqual("K2Node_VariableGet /Engine/EngineSky/BP_Sky_Sphere.BP_Sky_Sphere:UserConstructionScript.K2Node_VariableGet_983", @event.GetFields()[1].String!)
```

<a id="sym-16818"></a>

## CpuProfiler_EventSpec_Serialize_Generic

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 187 · method

```
CpuProfiler_EventSpec_Serialize_Generic()
```

AST · строки 187–194

```
189 Вызывает SerializeAndAssertGenericEvent(_cpuProfilerEventSpecHex, CpuProfilerEventSpecEvent.EventType, true, 33, [ Field.FromInt(9524), Field.FromString("K2Node_VariableGet /Engine/EngineSky/BP_Sky_Sphere.BP_Sky_Sphere:UserConstructionScript.K2Node_VariableGet_983") ])
```

<a id="sym-16819"></a>

## CpuProfiler_EventSpec_Serialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 197 · method

```
CpuProfiler_EventSpec_Serialize()
```

AST · строки 197–201

```
199 Объявляет — CpuProfilerEventSpecEvent @event = new(9524, "K2Node_VariableGet /Engine/EngineSky/BP_Sky_Sphere.BP_Sky_Sphere:UserConstructionScript.K2Node_VariableGet_983");
200 Вызывает SerializeAndAssertEvent(_cpuProfilerEventSpecHex, @event, true, 33)
```

<a id="sym-16820"></a>

## CpuProfiler_EventBatch_Deserialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 204 · method

```
CpuProfiler_EventBatch_Deserialize()
```

AST · строки 204–216

```
206 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_cpuProfilerEventBatchHex1, CpuProfilerEventBatchEvent.EventType, false, 39);
207 Объявляет — byte[] eventData = @event.GetFields()[0].GetArray()!;
208 Вызывает Assert.AreEqual(241, eventData.Length)
210 Объявляет — CpuProfilerSerializer serializer = new(10000000);
211 Вызывает serializer.Read(eventData)
213 Объявляет — byte[] eventDataSerialized = serializer.Write()[0];
215 Вызывает AssertHexString(eventData, eventDataSerialized)
```

<a id="sym-16821"></a>

## CpuProfiler_EventBatch_Serialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 219 · method

```
CpuProfiler_EventBatch_Serialize()
```

AST · строки 219–224

```
221 Объявляет — byte[] data = HexStringToBytes("87 A7 EB AE 8A D1 0B 01 A7 02 02 04 FB 23 03 A4 0A 61 04 0B 05 F2 80 42 AA 1C EB 5C 06 C0 BC 03 17 07 02 47 08 C2 02 AB 15 09 AA 03 07 0A AE 01 05 0B D8 0D 05 0C B7 01 0D D8 03 00 03 0E A4 03 6F 0F 89 FF 03 10 F3 C4 04 11 60 06 A7 02 10 AB 19 12 B3 04 10 9F 11 13 0A 04 02 04 ED 03 10 91 11 14 80 01 02 97 02 10 A9 D6 0B 15 10 06 DD 03 10 CB 85 04 16 12 06 D3 01 10 89 16 17 0C 02 D6 02 07 18 DA 84 28 99 01 19 18 05 1A 0A A5 10 1B CD 01 1C 06 88 6A C5 49 1D B8 EB 24 A9 17 20 AF 01 10 CD F9 01 21 71 22 F2 AE 12 85 04 23 D1 0D 24 85 74 25 EA 58 91 0D 25 80 E6 02 A9 1C 25 88 CD 06 A7 27 25 D0 DA 09 8B 20 25 DE AD 0B AF 33 25 C0 A9 09 ED 23 25 C4 81 0A F5 2D 25 9A EC 0A F3 35 25 D4 CF 03 FF 19 25 BE 92 01 B1 0D 25 98 22");
222 Объявляет — CpuProfilerEventBatchEvent @event = new(data);
223 Вызывает SerializeAndAssertEvent(_cpuProfilerEventBatchHex1, @event, false, 39)
```

<a id="sym-16822"></a>

## CpuProfiler_EventBatch_EncodeDecodeTimestamp

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 227 · method

```
CpuProfiler_EventBatch_EncodeDecodeTimestamp()
```

AST · строки 227–249

```
229 Вложенное определение — static void AssertTimestamp(ulong expectedTimestamp, bool expectedIsScopeEnter)
237 Вызывает AssertTimestamp(0, true)
238 Вызывает AssertTimestamp(0, false)
239 Вызывает AssertTimestamp(1, true)
240 Вызывает AssertTimestamp(1, false)
241 Вызывает AssertTimestamp(14, true)
242 Вызывает AssertTimestamp(14, false)
243 Вызывает AssertTimestamp(255, true)
244 Вызывает AssertTimestamp(255, false)
245 Вызывает AssertTimestamp(256, true)
246 Вызывает AssertTimestamp(256, false)
247 Вызывает AssertTimestamp(4828284612, true)
248 Вызывает AssertTimestamp(4828284612, false)
```

<a id="sym-16823"></a>

## Deserialize_Logging_LogMessage

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 252 · method

```
Deserialize_Logging_LogMessage()
```

AST · строки 252–264

```
254 Объявляет — GenericEvent @event = DeserializeAndAssertGenericEvent(_loggingLogMessageHex, LoggingLogMessage.EventType, false, 26);
255 Объявляет — Field[] fields = @event.GetFields();
256 Вызывает Assert.AreEqual(140719801695668, fields[0].Long!.Value)
257 Вызывает Assert.AreEqual(25582215343012, fields[1].Long!.Value)
258 Объявляет — byte[] bytes = fields[2].GetArray()!;
259 Вызывает Assert.AreEqual(29, bytes.Length)
260 Вызывает Assert.AreEqual(0x02, bytes[0])
261 Вызывает Assert.AreEqual(0xC2, bytes[1])
262 Вызывает Assert.AreEqual(0x44, bytes[2])
263 Вызывает Assert.AreEqual(0x7E, bytes[25])
```

<a id="sym-16824"></a>

## SerializeEventWithAuxAndImportant

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 267 · method

```
SerializeEventWithAuxAndImportant()
```

AST · строки 267–286

```
269 Объявляет — ushort uid = 33;
270 Объявляет — using MemoryStream ms = new();
271 Объявляет — using BinaryWriter writer = new(ms);
273 Объявляет — Field[] fields = [ Field.FromInt(9524), Field.FromString("K2Node_VariableGet /Engine/EngineSky/BP_Sky_Sphere.BP_Sky_Sphere:UserConstructionScript.K2Node_VariableGet_983"), ];
278 Объявляет — GenericEvent @event = new(98989, fields, CpuProfilerEventSpecEvent.EventType);
279 Вызывает Assert.AreEqual(0x77, @event.Size)
281 Объявляет — TraceImportantEventHeader eventHeader = new(uid, @event.Size);
282 Вызывает eventHeader.Serialize(writer)
283 Вызывает @event.Serialize(20, writer)
285 Вызывает AssertHexString(_cpuProfilerEventSpecHex, ms.ToArray())
```

<a id="sym-16825"></a>

## AuxHeaderDeserialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 289 · method

```
AuxHeaderDeserialize()
```

AST · строки 289–299

```
292 Объявляет — using MemoryStream ms = new([0x01, 0xC1, 0x0D, 0x00]);
293 Объявляет — using BinaryReader reader = new(ms);
295 Записывает в (ushort uid, int fieldIndex, int size) значение GenericEvent.DeserializeAuxHeader(reader.ReadUInt32())
296 Вызывает Assert.AreEqual(PredefinedEventUid.AuxData, uid)
297 Вызывает Assert.AreEqual(1, fieldIndex)
298 Вызывает Assert.AreEqual(110, size)
```

<a id="sym-16826"></a>

## AuxHeaderSerialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 302 · method

```
AuxHeaderSerialize()
```

AST · строки 302–318

```
304 Объявляет — uint header = GenericEvent.SerializeAuxHeader(1, 1, 110);
305 Объявляет — using MemoryStream ms = new();
306 Объявляет — using BinaryWriter writer = new(ms);
307 Вызывает writer.Write(header)
308 Объявляет — byte[] data = ms.ToArray();
309 Вызывает Assert.AreEqual(0x01, data[0])
310 Вызывает Assert.AreEqual(0xC1, data[1])
311 Вызывает Assert.AreEqual(0x0D, data[2])
312 Вызывает Assert.AreEqual(0x00, data[3])
314 Записывает в (ushort uid, int fieldIndex, int size) значение GenericEvent.DeserializeAuxHeader(header)
315 Вызывает Assert.AreEqual(PredefinedEventUid.AuxData, uid)
316 Вызывает Assert.AreEqual(1, fieldIndex)
317 Вызывает Assert.AreEqual(110, size)
```

<a id="sym-16827"></a>

## StringToByteArray

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 320 · method

```
StringToByteArray(string hex)
```

AST · строки 320–330

```
322 Объявляет — int numChars = hex.Length;
323 Объявляет — byte[] bytes = new byte[numChars / 2];
324 Цикл — for (int i = 0; i < numChars; i += 2)
326   Записывает в bytes[i / 2] значение Convert.ToByte(hex.Substring(i, 2), 16)
329 Возвращает bytes
```

<a id="sym-16828"></a>

## HexStringToBytes

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 332 · method

```
HexStringToBytes(string hexData)
```

AST · строки 332–335

```
334 Возвращает StringToByteArray(hexData.Replace(" ", "", StringComparison.Ordinal))
```

<a id="sym-16829"></a>

## ToHexString

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 337 · method

```
ToHexString(byte[] ba)
```

AST · строки 337–340

```
339 Возвращает BitConverter.ToString(ba).Replace("-", " ", StringComparison.Ordinal)
```

<a id="sym-16830"></a>

## AssertHexString

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 342 · method

```
AssertHexString(string expected, string actual)
```

AST · строки 342–351

```
344 Если expected != actual
346   Вызывает Console.WriteLine("Expected:\n" + expected)
347   Вызывает Console.WriteLine("Actual:\n" + actual)
350 Вызывает Assert.AreEqual(expected, actual)
```

<a id="sym-16831"></a>

## AssertHexString

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 353 · method

```
AssertHexString(string expected, byte[] actual)
```

AST · строки 353–356

```
355 Вызывает AssertHexString(expected, ToHexString(actual))
```

<a id="sym-16832"></a>

## AssertHexString

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 358 · method

```
AssertHexString(byte[] expected, byte[] actual)
```

AST · строки 358–361

```
360 Вызывает AssertHexString(ToHexString(expected), ToHexString(actual))
```

<a id="sym-16833"></a>

## DeserializeAndAssertGenericEvent

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 363 · method

```
DeserializeAndAssertGenericEvent(string hexData, EventType eventType, bool isImportant, ushort expectedUid, uint? expectedSerial = 0)
```

AST · строки 363–389

```
365 Объявляет — byte[] block = HexStringToBytes(hexData);
366 Объявляет — using MemoryStream ms = new(block);
367 Объявляет — using BinaryReader reader = new(ms);
369 Объявляет — ushort uid;
370 Если isImportant
372   Объявляет — TraceImportantEventHeader eventHeader = TraceImportantEventHeader.Deserialize(reader);
373   Вызывает Assert.AreEqual(expectedUid, eventHeader.Uid)
374   Вызывает Assert.AreEqual(block.Length - TraceImportantEventHeader.HeaderSize, eventHeader.EventSize)
375   Записывает в uid значение eventHeader.Uid
378 Иначе
379   Записывает в uid значение reader.ReadPackedUid(out _)
380   Вызывает Assert.AreEqual(expectedUid, uid)
383 Объявляет — GenericEvent @event = GenericEvent.Deserialize(uid, reader, eventType);
384 Вызывает reader.EnsureEntireStreamIsConsumed()
386 Вызывает Assert.AreEqual(expectedSerial, @event.Serial)
387 Вызывает Assert.AreEqual(eventType.Fields.Count, @event.GetFields().Length)
388 Возвращает @event
```

<a id="sym-16834"></a>

## SerializeAndAssertGenericEvent

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 391 · method

```
SerializeAndAssertGenericEvent(string expectedHexData, EventType eventType, bool isImportant, ushort uid, Field[] fields, uint serial = 0)
```

AST · строки 391–414

```
393 Объявляет — using MemoryStream ms = new();
394 Объявляет — using BinaryWriter writer = new(ms);
396 Объявляет — byte[] expectedData = HexStringToBytes(expectedHexData);
397 Объявляет — GenericEvent @event = new(serial, fields, eventType);
399 Если isImportant
401   Объявляет — int expectedEventSize = expectedData.Length - TraceImportantEventHeader.HeaderSize;
402   Вызывает Assert.AreEqual(expectedEventSize, @event.Size)
403   Объявляет — TraceImportantEventHeader eventHeader = new(uid, @event.Size);
404   Вызывает eventHeader.Serialize(writer)
407 Иначе
408   Вызывает writer.WritePackedUid(uid)
411 Вызывает @event.Serialize(20, writer)
413 Вызывает AssertHexString(expectedHexData, ms.ToArray())
```

<a id="sym-16835"></a>

## SerializeAndAssertEvent

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/GenericEventTest.cs, строка 416 · method

```
SerializeAndAssertEvent(string expectedHexData, ITraceEvent @event, bool isImportant, ushort uid)
```

AST · строки 416–430

```
418 Объявляет — using MemoryStream ms = new();
419 Объявляет — using BinaryWriter writer = new(ms);
420 Вызывает @event.Serialize(uid, writer)
422 Если isImportant
424   Объявляет — byte[] expectedData = HexStringToBytes(expectedHexData);
425   Объявляет — int expectedEventSize = expectedData.Length - TraceImportantEventHeader.HeaderSize;
426   Вызывает Assert.AreEqual(expectedData.Length, @event.Size)
429 Вызывает AssertHexString(expectedHexData, ms.ToArray())
```

<a id="sym-16836"></a>

## ShortByteHandling

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/TransportPacketTest.cs, строка 15 · method

```
ShortByteHandling()
```

AST · строки 15–27

```
17 Объявляет — ushort val1 = 0x1234;
18 Вызывает Assert.AreEqual(0x34, BinaryReaderExtensions.GetLowByte(val1))
19 Вызывает Assert.AreEqual(0x12, BinaryReaderExtensions.GetHighByte(val1))
21 Объявляет — ushort val2 = BinaryReaderExtensions.MakeShort(0x56, 0x78);
22 Вызывает Assert.AreEqual(0x56, BinaryReaderExtensions.GetLowByte(val2))
23 Вызывает Assert.AreEqual(0x78, BinaryReaderExtensions.GetHighByte(val2))
25 Объявляет — ushort val3 = BinaryReaderExtensions.MakeShort(0x25, 0x00);
26 Вызывает Assert.AreEqual(0x25, val3)
```

<a id="sym-16837"></a>

## GetPackedUid

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/TransportPacketTest.cs, строка 30 · method

```
GetPackedUid()
```

AST · строки 30–55

```
32 Вложенное определение — static void AssertGetPackedUid(ushort expectedUid, bool expectedIsTwoByteUid, byte uidLow, byte uidHigh)
38 Вызывает AssertGetPackedUid(0x05, false, 0x0A, 0x08)
39 Вызывает AssertGetPackedUid(0x13, false, 0x26, 0x00)
40 Вызывает AssertGetPackedUid(4, false, 0x08, 0x25)
41 Вызывает AssertGetPackedUid(4, false, 0x08, 0x29)
42 Вызывает AssertGetPackedUid(5, false, 0x0A, 0x08)
43 Вызывает AssertGetPackedUid(8, false, 0x10, 0xE5)
44 Вызывает AssertGetPackedUid(12, false, 0x18, 0xCA)
45 Вызывает AssertGetPackedUid(5, false, 0x0A, 0x0A)
46 Вызывает AssertGetPackedUid(12, false, 0x18, 0xF3)
48 Вызывает AssertGetPackedUid(17, true, 0x23, 0x00)
49 Вызывает AssertGetPackedUid(18, true, 0x25, 0x00)
50 Вызывает AssertGetPackedUid(39, true, 0x4F, 0x00)
51 Вызывает AssertGetPackedUid(41, true, 0x53, 0x00)
52 Вызывает AssertGetPackedUid(0x12, true, 0x25, 0x00)
53 Вызывает AssertGetPackedUid(0x13, true, 0x27, 0x00)
54 Вызывает AssertGetPackedUid(0x4513, true, 0x27, 0x45)
```

<a id="sym-16838"></a>

## WritePackedUid

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/TransportPacketTest.cs, строка 58 · method

```
WritePackedUid()
```

AST · строки 58–84

```
60 Вложенное определение — static void AssertWriteUid(ushort uid, bool expectTwoByteUid)
73 Вызывает AssertWriteUid(0x00, false)
74 Вызывает AssertWriteUid(0x0A, false)
75 Вызывает AssertWriteUid(0x05, false)
77 Вызывает AssertWriteUid(17, true)
78 Вызывает AssertWriteUid(18, true)
79 Вызывает AssertWriteUid(126, true)
81 Вызывает Assert.ThrowsExactly<NotImplementedException>(() => AssertWriteUid(127, true))
82 Вызывает Assert.ThrowsExactly<NotImplementedException>(() => AssertWriteUid(128, true))
83 Вызывает Assert.ThrowsExactly<NotImplementedException>(() => AssertWriteUid(4362, true))
```

<a id="sym-16839"></a>

## Deserialize7Bit

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/TransportPacketTest.cs, строка 87 · method

```
Deserialize7Bit()
```

AST · строки 87–122

```
89 Вложенное определение — static void Assert7Bit(ulong expectedValue, string actualBytesHex)
97 Вызывает Assert7Bit(0, "00")
98 Вызывает Assert7Bit(1, "01")
99 Вызывает Assert7Bit(127, "7F")
100 Вызывает Assert7Bit(128, "80 01")
101 Вызывает Assert7Bit(129, "81 01")
103 Вызывает Assert7Bit(16383, "FF 7F")
104 Вызывает Assert7Bit(16384, "80 80 01")
105 Вызывает Assert7Bit(16385, "81 80 01")
107 Вызывает Assert7Bit(2097151, "FF FF 7F")
108 Вызывает Assert7Bit(2097152, "80 80 80 01")
109 Вызывает Assert7Bit(2097153, "81 80 80 01")
111 Вызывает Assert7Bit(268435455, "FF FF FF 7F")
112 Вызывает Assert7Bit(268435456, "80 80 80 80 01")
113 Вызывает Assert7Bit(268435457, "81 80 80 80 01")
115 Вызывает Assert7Bit(34359738367, "FF FF FF FF 7F")
116 Вызывает Assert7Bit(34359738368, "80 80 80 80 80 01")
117 Вызывает Assert7Bit(34359738369, "81 80 80 80 80 01")
119 Вызывает Assert7Bit(562949953421311, "FF FF FF FF FF FF 7F")
120 Вызывает Assert7Bit(562949953421312, "80 80 80 80 80 80 80 01")
121 Вызывает Assert7Bit(562949953421313, "81 80 80 80 80 80 80 01")
```

<a id="sym-16840"></a>

## Serialize7Bit

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/TransportPacketTest.cs, строка 125 · method

```
Serialize7Bit()
```

AST · строки 125–166

```
127 Вложенное определение — static void Assert7Bit(ulong value, string expectedBytesHex)
141 Вызывает Assert7Bit(0, "00")
142 Вызывает Assert7Bit(1, "01")
143 Вызывает Assert7Bit(127, "7F")
144 Вызывает Assert7Bit(128, "80 01")
145 Вызывает Assert7Bit(129, "81 01")
147 Вызывает Assert7Bit(16383, "FF 7F")
148 Вызывает Assert7Bit(16384, "80 80 01")
149 Вызывает Assert7Bit(16385, "81 80 01")
151 Вызывает Assert7Bit(2097151, "FF FF 7F")
152 Вызывает Assert7Bit(2097152, "80 80 80 01")
153 Вызывает Assert7Bit(2097153, "81 80 80 01")
155 Вызывает Assert7Bit(268435455, "FF FF FF 7F")
156 Вызывает Assert7Bit(268435456, "80 80 80 80 01")
157 Вызывает Assert7Bit(268435457, "81 80 80 80 01")
159 Вызывает Assert7Bit(34359738367, "FF FF FF FF 7F")
160 Вызывает Assert7Bit(34359738368, "80 80 80 80 80 01")
161 Вызывает Assert7Bit(34359738369, "81 80 80 80 80 01")
163 Вызывает Assert7Bit(562949953421311, "FF FF FF FF FF FF 7F")
164 Вызывает Assert7Bit(562949953421312, "80 80 80 80 80 80 80 01")
165 Вызывает Assert7Bit(562949953421313, "81 80 80 80 80 80 80 01")
```

<a id="sym-16841"></a>

## SerializeDeserializeWithStubs

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/TransportPacketTest.cs, строка 169 · method

```
SerializeDeserializeWithStubs()
```

AST · строки 169–217

```
171 Объявляет — StubTraceEvent event1 = new(1000, 20);
172 Объявляет — StubTraceEvent event2 = new(2000, 30);
173 Объявляет — ushort uid1 = 5555;
174 Объявляет — ushort uid2 = 6666;
177 Объявляет — using MemoryStream ms = new();
178 Объявляет — using BinaryWriter writer = new(ms);
179 Объявляет — TransportPacket packet = TransportPacket.Create(0, 0);
180 Вызывает packet.Serialize(writer, [(uid1, event1 as ITraceEvent), (uid2, event2 as ITraceEvent)])
182 Записывает в ms.Position значение 0
183 Объявляет — using BinaryReader reader = new(ms);
185 Объявляет — TransportPacket deserializedPacket = TransportPacket.Deserialize(reader);
186 Вызывает Assert.AreEqual(0, deserializedPacket.ThreadIdAndMarkers)
187 Вызывает Assert.AreEqual(event1.Size + event2.Size, deserializedPacket.GetData().Length)
191 Объявляет — using MemoryStream ms = new();
192 Объявляет — using BinaryWriter writer = new(ms);
193 Объявляет — TransportPacket packet = TransportPacket.Create(0, 1);
194 Вызывает packet.Serialize(writer, [])
196 Записывает в ms.Position значение 0
197 Объявляет — using BinaryReader reader = new(ms);
199 Объявляет — TransportPacket deserializedPacket = TransportPacket.Deserialize(reader);
200 Вызывает Assert.AreEqual(1, deserializedPacket.ThreadIdAndMarkers)
201 Вызывает Assert.AreEqual(0, deserializedPacket.GetData().Length)
205 Объявляет — using MemoryStream ms = new();
206 Объявляет — using BinaryWriter writer = new(ms);
207 Объявляет — TransportPacket packet = TransportPacket.Create(0, 12345);
208 Вызывает packet.Serialize(writer, [])
210 Записывает в ms.Position значение 0
211 Объявляет — using BinaryReader reader = new(ms);
213 Объявляет — TransportPacket deserializedPacket = TransportPacket.Deserialize(reader);
214 Вызывает Assert.AreEqual(12345, deserializedPacket.ThreadIdAndMarkers)
215 Вызывает Assert.AreEqual(0, deserializedPacket.GetData().Length)
```

<a id="sym-16842"></a>

## SerializeDeserialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/TransportPacketTest.cs, строка 220 · method

```
SerializeDeserialize()
```

AST · строки 220–264

```
222 Объявляет — TraceNewTraceEvent event1 = new(25582215261913, 10000000, 21069, 8);
223 Объявляет — DiagnosticsSession2Event event2 = new("Win64", "UnrealEditor", @" D:\depot\starship-main\QAGame\QAGame.uproject -trace=cpu -game", "++UE5+Main", "++UE5+Main-CL-17442524", 17442524, 3, 4);
224 Объявляет — CpuProfilerEventSpecEvent event3 = new(9524, "K2Node_VariableGet /Engine/EngineSky/BP_Sky_Sphere.BP_Sky_Sphere:UserConstructionScript.K2Node_VariableGet_983");
226 Объявляет — ushort uid1 = 10;
227 Объявляет — ushort uid2 = 20;
228 Объявляет — ushort uid3 = 30;
231 Объявляет — using MemoryStream ms = new();
232 Объявляет — using BinaryWriter writer = new(ms);
233 Объявляет — TransportPacket packet = TransportPacket.Create(0, 0);
234 Вызывает packet.Serialize(writer, [(uid1, event1 as ITraceEvent), (uid2, event2 as ITraceEvent)])
236 Записывает в ms.Position значение 0
237 Объявляет — using BinaryReader reader = new(ms);
239 Объявляет — TransportPacket deserializedPacket = TransportPacket.Deserialize(reader);
240 Вызывает Assert.AreEqual(0, deserializedPacket.ThreadIdAndMarkers)
241 Вызывает Assert.AreEqual(event1.Size + event2.Size, deserializedPacket.GetData().Length)
242 Вызывает reader.EnsureEntireStreamIsConsumed()
246 Объявляет — using MemoryStream ms = new();
247 Объявляет — using BinaryWriter writer = new(ms);
248 Объявляет — TransportPacket packet = TransportPacket.Create(0, 0);
249 Вызывает packet.Serialize(writer, [ (uid1, event1.Type as ITraceEvent), (uid2, event2.Type as ITraceEvent), (uid3, event3.Type as ITraceEvent) ])
256 Записывает в ms.Position значение 0
257 Объявляет — using BinaryReader reader = new(ms);
259 Объявляет — TransportPacket deserializedPacket = TransportPacket.Deserialize(reader);
260 Вызывает Assert.AreEqual(0, deserializedPacket.ThreadIdAndMarkers)
261 Вызывает Assert.AreEqual(event1.Type.Size + event2.Type.Size + event3.Type.Size, deserializedPacket.GetData().Length)
262 Вызывает reader.EnsureEntireStreamIsConsumed()
```

<a id="sym-16843"></a>

## StubTraceEvent

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/UnrealInsightsTest.cs, строка 19 · method

```
StubTraceEvent(uint val1, byte val2)
```

Границы Ctags · строки 19–23

```
21 Записывает в _val1 значение val1
22 Записывает в _val2 значение val2
```

<a id="sym-16844"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/UnrealInsightsTest.cs, строка 28 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 28–32

```
30 Вызывает writer.Write(_val1)
31 Вызывает writer.Write(_val2)
```

<a id="sym-16845"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/UnrealInsightsTest.cs, строка 34 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 34–37

```
36 Возвращает new StubTraceEvent(reader.ReadUInt32(), reader.ReadByte())
```

<a id="sym-16846"></a>

## SerializeDeserialize

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/UnrealInsightsTest.cs, строка 44 · method

```
SerializeDeserialize()
```

AST · строки 44–66

```
46 Объявляет — uint test1 = 222;
47 Объявляет — uint test2 = 333;
48 Объявляет — ulong test3 = 444;
49 Объявляет — ushort eventSize = 4 + 4 + 8;
51 Объявляет — using MemoryStream ms = new();
52 Объявляет — using BinaryWriter writer = new(ms);
53 Вызывает new TraceImportantEventHeader(1000, eventSize).Serialize(writer)
54 Вызывает writer.Write(test1)
55 Вызывает writer.Write(test2)
56 Вызывает writer.Write(test3)
58 Записывает в ms.Position значение 0
59 Объявляет — using BinaryReader reader = new(ms);
60 Объявляет — TraceImportantEventHeader eventHeader = TraceImportantEventHeader.Deserialize(reader);
61 Вызывает Assert.AreEqual(1000, eventHeader.Uid)
62 Вызывает Assert.AreEqual(eventSize, eventHeader.EventSize)
63 Вызывает Assert.AreEqual(test1, reader.ReadUInt32())
64 Вызывает Assert.AreEqual(test2, reader.ReadUInt32())
65 Вызывает Assert.AreEqual(test3, reader.ReadUInt64())
```

<a id="sym-16847"></a>

## WriteUtraceFile

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/UnrealInsightsTest.cs, строка 73 · method

```
WriteUtraceFile()
```

AST · строки 73–131

```
75 Объявляет — using MemoryStream ms = new();
76 Объявляет — using BinaryWriter binaryWriter = new(ms);
78 Объявляет — UnrealInsightsWriter writer = new();
80 Объявляет — TraceNewTraceEvent newTraceEvent1 = new(1001, 2001, 31, 8);
81 Объявляет — TraceNewTraceEvent newTraceEvent2 = new(1002, 2002, 32, 8);
82 Объявляет — TraceNewTraceEvent newTraceEvent3 = new(1003, 2003, 33, 8);
83 Объявляет — CpuProfilerEventSpecEvent cpu1 = new(400, "MyCpuEventSpecEvent1");
85 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, newTraceEvent1)
86 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, newTraceEvent2)
87 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, newTraceEvent3)
88 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpu1)
89 Вызывает writer.Write(binaryWriter)
91 Записывает в ms.Position значение 0
93 Объявляет — UnrealInsightsReader reader = new();
94 Вызывает reader.Read(ms)
95 Вызывает reader.PrintEventSummary()
96 Вызывает Assert.AreEqual(4, reader.EventTypes.Count)
98 Вызывает Assert.AreEqual(0, reader.EventsPerThread[TransportPacket.ThreadIdEvents].Count)
99 Вызывает Assert.AreEqual(4, reader.EventsPerThread[TransportPacket.ThreadIdImportants].Count)
102 Объявляет — GenericEvent @event = (GenericEvent)reader.EventsPerThread[1][0];
103 Объявляет — Field[] fields = @event.GetFields();
104 Вызывает Assert.AreEqual(1001, fields[0].Long!.Value)
105 Вызывает Assert.AreEqual(2001, fields[1].Long!.Value)
106 Вызывает Assert.AreEqual(31, fields[2].Int!.Value)
107 Вызывает Assert.AreEqual(8, fields[3].Int!.Value)
110 Объявляет — GenericEvent @event = (GenericEvent)reader.EventsPerThread[1][1];
111 Объявляет — Field[] fields = @event.GetFields();
112 Вызывает Assert.AreEqual(1002, fields[0].Long!.Value)
113 Вызывает Assert.AreEqual(2002, fields[1].Long!.Value)
114 Вызывает Assert.AreEqual(32, fields[2].Int!.Value)
115 Вызывает Assert.AreEqual(8, fields[3].Int!.Value)
118 Объявляет — GenericEvent @event = (GenericEvent)reader.EventsPerThread[1][2];
119 Объявляет — Field[] fields = @event.GetFields();
120 Вызывает Assert.AreEqual(1003, fields[0].Long!.Value)
121 Вызывает Assert.AreEqual(2003, fields[1].Long!.Value)
122 Вызывает Assert.AreEqual(33, fields[2].Int!.Value)
123 Вызывает Assert.AreEqual(8, fields[3].Int!.Value)
126 Объявляет — GenericEvent @event = (GenericEvent)reader.EventsPerThread[1][3];
127 Объявляет — Field[] fields = @event.GetFields();
128 Вызывает Assert.AreEqual(400, fields[0].Int!.Value)
129 Вызывает Assert.AreEqual("MyCpuEventSpecEvent1", fields[1].String!)
```

<a id="sym-16848"></a>

## WriteUtraceExample

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/UnrealInsightsTest.cs, строка 134 · method

```
WriteUtraceExample()
```

AST · строки 134–193

```
136 Объявляет — using MemoryStream ms = new();
137 Объявляет — using BinaryWriter binaryWriter = new(ms);
138 Объявляет — UnrealInsightsWriter writer = new();
140 Объявляет — byte[] cpuBatchData1 = GenericEventTest.HexStringToBytes("87 A7 EB AE 8A D1 0B 01 A7 02 02 04 FB 23 03 A4 0A 61 04 0B 05 F2 80 42 AA 1C EB 5C 06 C0 BC 03 17 07 02 47 08 C2 02 AB 15 09 AA 03 07 0A AE 01 05 0B D8 0D 05 0C B7 01 0D D8 03 00 03 0E A4 03 6F 0F 89 FF 03 10 F3 C4 04 11 60 06 A7 02 10 AB 19 12 B3 04 10 9F 11 13 0A 04 02 04 ED 03 10 91 11 14 80 01 02 97 02 10 A9 D6 0B 15 10 06 DD 03 10 CB 85 04 16 12 06 D3 01 10 89 16 17 0C 02 D6 02 07 18 DA 84 28 99 01 19 18 05 1A 0A A5 10 1B CD 01 1C 06 88 6A C5 49 1D B8 EB 24 A9 17 20 AF 01 10 CD F9 01 21 71 22 F2 AE 12 85 04 23 D1 0D 24 85 74 25 EA 58 91 0D 25 80 E6 02 A9 1C 25 88 CD 06 A7 27 25 D0 DA 09 8B 20 25 DE AD 0B AF 33 25 C0 A9 09 ED 23 25 C4 81 0A F5 2D 25 9A EC 0A F3 35 25 D4 CF 03 FF 19 25 BE 92 01 B1 0D 25 98 22");
142 Объявляет — ulong cycleFrequency = 10000000;
143 Объявляет — TraceNewTraceEvent newTrace1 = new(25582215261913, cycleFrequency, 21069, 8);
144 Объявляет — TraceThreadInfoEvent threadInfo1 = new(2, 171380, -1, "GameThread");
145 Объявляет — TraceThreadInfoEvent threadInfo2 = new(3, 0, 2147483647, "Trace");
146 Объявляет — DiagnosticsSession2Event diagnosticsSession = new("Finally it works", "HELLO WORLD", "QAGame.uproject -trace=cpu -game", "++UE5+Main", "++UE5+Main-CL-17442524", 1000, 3, 4);
147 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec1 = new(1, "MyCpuEventSpecEvent1");
148 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec2 = new(2, "MyCpuEventSpecEvent2");
149 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec3 = new(3, "MyCpuEventSpecEvent3");
150 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec4 = new(4, "MyCpuEventSpecEvent4");
151 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec5 = new(5, "MyCpuEventSpecEvent5");
152 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec6 = new(6, "MyCpuEventSpecEvent6");
153 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec7 = new(7, "MyCpuEventSpecEvent7");
154 Объявляет — CpuProfilerEventSpecEvent cpuEventSpec8 = new(8, "MyCpuEventSpecEvent8");
155 Объявляет — CpuProfilerEventSpecEvent cpuEventSpecTesting = new(9, "TestingSome");
156 Объявляет — CpuProfilerEventBatchEvent cpuBatch1 = new(cpuBatchData1);
158 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, newTrace1)
159 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, threadInfo1)
160 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, threadInfo2)
161 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, diagnosticsSession)
163 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec1)
164 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec2)
165 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec3)
166 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec4)
167 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec5)
168 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec6)
169 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec7)
170 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpec8)
171 Вызывает writer.AddEvent(TransportPacket.ThreadIdImportants, cpuEventSpecTesting)
173 Вызывает writer.AddEvent(2, cpuBatch1)
175 Объявляет — CpuProfilerSerializer cpuSerializerThread3 = new(cycleFrequency);
176 Вызывает cpuSerializerThread3.ScopeEvents.Add(new CpuProfilerScopeEvent(25582215261913 + 400 * 1000, true, cpuEventSpecTesting.Id))
177 Вызывает cpuSerializerThread3.ScopeEvents.Add(new CpuProfilerScopeEvent(25582215261913 + (cycleFrequency * cycleFrequency), false, null))
179 Объявляет — List<byte[]> eventBatchData = cpuSerializerThread3.Write();
180 Перебор — foreach (byte[] data in eventBatchData)
182   Вызывает writer.AddEvent(3, new CpuProfilerEventBatchEvent(data))
184 Вызывает writer.Write(binaryWriter)
186 Вызывает ms.Seek(0, SeekOrigin.Begin)
188 Объявляет — UnrealInsightsReader reader = new();
189 Вызывает reader.Read(ms)
190 Вызывает reader.PrintEventSummary()
192 Вызывает Assert.AreEqual(0, reader.EventsPerThread[TransportPacket.ThreadIdEvents].Count)
```

<a id="sym-16849"></a>

## ReadUtraceFile

Source/Programs/Shared/EpicGames.Tracing.Tests/UnrealInsights/UnrealInsightsTest.cs, строка 196 · method

```
ReadUtraceFile()
```

AST · строки 196–246

```
198 Объявляет — string exampleDecompTrace = "UnrealInsights/example_trace.decomp.utrace";
200 Объявляет — UnrealInsightsReader reader = new();
201 Объявляет — using FileStream stream = File.Open(exampleDecompTrace, FileMode.Open);
202 Вызывает reader.Read(stream)
203 Вызывает reader.PrintEventSummary()
205 Вызывает Assert.AreEqual(6281, reader.NumTransportPacketsRead)
206 Объявляет — Dictionary<ushort, List<ITraceEvent>> eventsPerUid = reader.GetEventsPerUid();
208 Вложенное определение — void AssertEvent(ushort uid, string expectedName, int expectedCount)
216 Вызывает AssertEvent(16, "$Trace.NewTrace", 1)
217 Вызывает AssertEvent(17, "$Trace.ThreadTiming", 71)
218 Вызывает AssertEvent(18, "Memory.MemoryScope", 16614)
219 Вызывает AssertEvent(19, "Logging.LogCategory", 741)
220 Вызывает AssertEvent(20, "Memory.MemoryScopeRealloc", 6262)
221 Вызывает AssertEvent(21, "Stats.Spec", 972)
222 Вызывает AssertEvent(22, "CsvProfiler.RegisterCategory", 51)
223 Вызывает AssertEvent(23, "CsvProfiler.DefineDeclaredStat", 159)
224 Вызывает AssertEvent(24, "Counters.Spec", 85)
225 Вызывает AssertEvent(25, "Logging.LogMessageSpec", 6)
226 Вызывает AssertEvent(26, "Logging.LogMessage", 11)
227 Вызывает AssertEvent(27, "CsvProfiler.DefineInlineStat", 1)
228 Вызывает AssertEvent(28, "LoadTime.ClassInfo", 1)
229 Вызывает AssertEvent(29, "SlateTrace.AddWidget", 1)
230 Вызывает AssertEvent(30, "SlateTrace.WidgetInfo", 1)
231 Вызывает AssertEvent(31, "Misc.BookmarkSpec", 2)
232 Вызывает AssertEvent(32, "Misc.Bookmark", 2)
233 Вызывает AssertEvent(33, "CpuProfiler.EventSpec", 13003)
234 Вызывает AssertEvent(34, "Diagnostics.Session2", 1)
235 Вызывает AssertEvent(35, "Trace.ChannelToggle", 32)
236 Вызывает AssertEvent(36, "$Trace.ThreadInfo", 100)
237 Вызывает AssertEvent(37, "Trace.ChannelAnnounce", 34)
238 Вызывает AssertEvent(38, "$Trace.ThreadGroupBegin", 12)
239 Вызывает AssertEvent(39, "CpuProfiler.EventBatch", 64354)
240 Вызывает AssertEvent(40, "$Trace.ThreadGroupEnd", 12)
241 Вызывает AssertEvent(41, "Cpu.CacheResourceShadersForRendering", 109)
242 Вызывает AssertEvent(42, "SourceFilters.FilterClass", 2)
243 Вызывает AssertEvent(43, "WorldSourceFilters.WorldInstance", 1)
244 Вызывает AssertEvent(44, "WorldSourceFilters.WorldOperation", 2)
245 Вызывает AssertEvent(45, "CpuProfiler.EndThread", 66)
```

<a id="sym-16850"></a>

## ReadBytesStrict

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 15 · method

```
ReadBytesStrict(this BinaryReader reader, int count)
```

AST · строки 15–24

```
17 Объявляет — byte[] result = reader.ReadBytes(count);
18 Если result.Length != count
20   Выбрасывает исключение — throw new EndOfStreamException();
23 Возвращает result
```

<a id="sym-16851"></a>

## IsBitSet

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 32 · method

```
IsBitSet(byte value, int pos)
```

AST · строки 32–35

```
34 Возвращает (value & (1 << pos)) != 0
```

<a id="sym-16852"></a>

## IsTwoByteUid

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 37 · method

```
IsTwoByteUid(byte uidLow)
```

AST · строки 37–40

```
39 Возвращает IsBitSet(uidLow, 0)
```

<a id="sym-16853"></a>

## GetHighByte

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 42 · method

```
GetHighByte(ushort a)
```

AST · строки 42–45

```
44 Возвращает (byte)(a >> 8)
```

<a id="sym-16854"></a>

## GetLowByte

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 47 · method

```
GetLowByte(ushort a)
```

AST · строки 47–50

```
49 Возвращает (byte)(a & 0xff)
```

<a id="sym-16855"></a>

## GetHighWord

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 52 · method

```
GetHighWord(uint a)
```

AST · строки 52–55

```
54 Возвращает (ushort)(a >> 16)
```

<a id="sym-16856"></a>

## GetLowWord

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 57 · method

```
GetLowWord(uint a)
```

AST · строки 57–60

```
59 Возвращает (ushort)(a & 0xffff)
```

<a id="sym-16857"></a>

## MakeShort

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 62 · method

```
MakeShort(byte lowByte, byte highByte)
```

AST · строки 62–65

```
64 Возвращает (ushort)((byte)(lowByte & 0xff) | (ushort)(highByte & 0xff) << 8)
```

<a id="sym-16858"></a>

## GetPackedUid

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 67 · method

```
GetPackedUid(byte uidLow, byte uidHigh, out bool isTwoByteUidArg)
```

AST · строки 67–80

```
76 Записывает в isTwoByteUidArg значение IsTwoByteUid(uidLow)
77 Объявляет — byte uidLowNoBit = (byte)(uidLow >> 1);
79 Возвращает MakeShort(uidLowNoBit, isTwoByteUidArg ? uidHigh : (byte)0x00)
```

<a id="sym-16859"></a>

## ReadPackedUid

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 82 · method

```
ReadPackedUid(this BinaryReader reader, out bool isTwoByteUid)
```

AST · строки 82–95

```
84 Объявляет — byte uidLow = reader.ReadByte();
85 Объявляет — byte uidHigh = reader.ReadByte();
86 Обновляет reader.BaseStream.Position операцией -= с 1
88 Объявляет — ushort uid = GetPackedUid(uidLow, uidHigh, out isTwoByteUid);
89 Если isTwoByteUid
91   Вызывает reader.ReadByte()
94 Возвращает uid
```

<a id="sym-16860"></a>

## EnsureEntireStreamIsConsumed

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 97 · method

```
EnsureEntireStreamIsConsumed(this BinaryReader reader)
```

AST · строки 97–104

```
99 Объявляет — bool isEntireStreamConsumed = reader.BaseStream.Position == reader.BaseStream.Length;
100 Если !isEntireStreamConsumed
102   Выбрасывает исключение — throw new Exception($"Entire stream/buffer was not consumed. Pos={reader.BaseStream.Position} Len={reader.BaseStream.Length}");
```

<a id="sym-16861"></a>

## IsEntireStreamConsumed

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 106 · method

```
IsEntireStreamConsumed(this BinaryReader reader)
```

AST · строки 106–109

```
108 Возвращает reader.BaseStream.Position == reader.BaseStream.Length
```

<a id="sym-16862"></a>

## WritePackedUid

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 114 · method

```
WritePackedUid(this BinaryWriter writer, ushort uid)
```

AST · строки 114–136

```
116 Если uid < PredefinedEventUid.WellKnownNum
118   Объявляет — byte uidLow = (byte)uid;
119   Записывает в uidLow значение (byte)(uidLow << 1)
121   Вызывает writer.Write(uidLow)
123 Иначе
123   Если uid < 127
125     Объявляет — byte uidLow = BinaryReaderExtensions.GetLowByte(uid);
126     Объявляет — byte uidHigh = BinaryReaderExtensions.GetHighByte(uid);
127     Записывает в uidLow значение (byte)(uidLow << 1)
128     Записывает в uidLow значение (byte)(uidLow | 1)
129     Вызывает writer.Write(uidLow)
130     Вызывает writer.Write(uidHigh)
133   Иначе
134     Выбрасывает исключение — throw new NotImplementedException("Handling of UIDs >= 127 not implemented");
```

<a id="sym-16863"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 143 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

Явное объявление · строки 143–143

```
143 Объявляет член интерфейса ITraceEvent. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-16864"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 150 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 150–150

```
150 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16865"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 157 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 157–157

```
157 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16866"></a>

## EnterScopeEventTimestamp

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 166 · method

```
EnterScopeEventTimestamp(ulong timestamp)
```

Границы Ctags · строки 166–169

```
168 Записывает в Timestamp значение timestamp
```

<a id="sym-16867"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 171 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 171–171

```
171 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16868"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 173 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 173–185

```
175 Объявляет — ulong value = reader.ReadUInt64();
176 Объявляет — ushort uidFound = BinaryReaderExtensions.GetPackedUid((byte)(value & 0xFF), 0x00, out bool _);
178 Если uidFound != PredefinedEventUid.EnterScope_T
180   Выбрасывает исключение — throw new ArgumentException($"Bad UID found when deserializing 0x{uidFound:X4}/{uidFound}");
183 Объявляет — ulong timestamp = value >> 8;
184 Возвращает new EnterScopeEventTimestamp(timestamp)
```

<a id="sym-16869"></a>

## LeaveScopeEventTimestamp

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 195 · method

```
LeaveScopeEventTimestamp(ulong timestamp)
```

Границы Ctags · строки 195–198

```
197 Записывает в _timestamp значение timestamp
```

<a id="sym-16870"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 200 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 200–200

```
200 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16871"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 202 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 202–214

```
204 Объявляет — ulong value = reader.ReadUInt64();
205 Объявляет — ushort uidFound = BinaryReaderExtensions.GetPackedUid((byte)(value & 0xFF), 0x00, out bool _);
207 Если uidFound != PredefinedEventUid.LeaveScope_T
209   Выбрасывает исключение — throw new ArgumentException($"Bad UID found when deserializing 0x{uidFound:X4}/{uidFound}");
212 Объявляет — ulong timestamp = value >> 8;
213 Возвращает new LeaveScopeEventTimestamp(timestamp)
```

<a id="sym-16872"></a>

## TraceImportantEventHeader

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 224 · method

```
TraceImportantEventHeader(ushort uid, ushort eventSize)
```

Границы Ctags · строки 224–231

```
226 Операция — #pragma warning disable CA1508 // Avoid dead conditional code
227 Вызывает Debug.Assert(HeaderSize == 4)
228 Операция — #pragma warning restore CA1508 // Avoid dead conditional code
229 Записывает в Uid значение uid
230 Записывает в EventSize значение eventSize
```

<a id="sym-16873"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 233 · method

```
Serialize(BinaryWriter writer)
```

AST · строки 233–237

```
235 Вызывает writer.Write(Uid)
236 Вызывает writer.Write(EventSize)
```

<a id="sym-16874"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events.cs, строка 239 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 239–243

```
241 Объявляет — ushort uid = reader.ReadUInt16();
242 Возвращает new TraceImportantEventHeader(uid, reader.ReadUInt16())
```

<a id="sym-16875"></a>

## CpuProfilerEventSpecEvent

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 25 · method

```
CpuProfilerEventSpecEvent(uint id, string name)
```

Границы Ctags · строки 25–37

```
27 Записывает в Id значение id
28 Записывает в _name значение name
30 Объявляет — Field[] fields = [ Field.FromInt((int) Id), Field.FromString(_name), ];
36 Записывает в _genericEvent значение new GenericEvent(0, fields, EventType)
```

<a id="sym-16876"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 39 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 39–43

```
41 Вызывает new TraceImportantEventHeader(uid, _genericEvent.Size).Serialize(writer)
42 Вызывает _genericEvent.Serialize(uid, writer)
```

<a id="sym-16877"></a>

## CpuProfilerEventBatchEvent

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 56 · method

```
CpuProfilerEventBatchEvent(byte[] data)
```

Границы Ctags · строки 56–60

```
58 Объявляет — Field[] fields = [Field.FromArray(data)];
59 Записывает в _genericEvent значение new GenericEvent(0, fields, EventType)
```

<a id="sym-16878"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 62 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 62–66

```
64 Вызывает writer.WritePackedUid(uid)
65 Вызывает _genericEvent.Serialize(uid, writer)
```

<a id="sym-16879"></a>

## CpuProfilerScopeEvent

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 75 · method

```
CpuProfilerScopeEvent(ulong timestamp, bool isEnterScope, uint? specId)
```

Границы Ctags · строки 75–80

```
77 Записывает в Timestamp значение timestamp
78 Записывает в IsEnterScope значение isEnterScope
79 Записывает в SpecId значение specId
```

<a id="sym-16880"></a>

## ToString

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 82 · method

```
ToString()
```

AST · строки 82–86

```
84 Объявляет — string name = IsEnterScope ? "EnterScope" : "ExitScope";
85 Возвращает $"{nameof(CpuProfilerScopeEvent)}({name} {nameof(Timestamp)}={Timestamp} {nameof(SpecId)}={SpecId})"
```

<a id="sym-16881"></a>

## CpuProfilerSerializer

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 97 · method

```
CpuProfilerSerializer(ulong cycleFrequency)
```

Границы Ctags · строки 97–100

```
99 Записывает в _cycleFrequency значение cycleFrequency
```

<a id="sym-16882"></a>

## Read

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 102 · method

```
Read(byte[] eventBatchData)
```

AST · строки 102–137

```
104 Объявляет — using MemoryStream ms = new(eventBatchData);
105 Объявляет — using BinaryReader reader = new(ms);
107 Объявляет — ulong absTimestamp = 0;
108 Объявляет — ulong lastTimestamp = 0;
110 Цикл с условием — while (reader.BaseStream.Position != reader.BaseStream.Length)
112   Объявляет — ulong value = TraceUtils.Read7BitUint(reader);
113   Записывает в (ulong timestamp, bool isEnterScope) значение DecodeTimestamp(value)
115   Если absTimestamp == 0
117     Записывает в absTimestamp значение timestamp
120   Иначе
121     Записывает в timestamp значение lastTimestamp + timestamp * _cycleFrequency
123   Записывает в lastTimestamp значение timestamp
125   Если isEnterScope
127     Объявляет — ulong specId = TraceUtils.Read7BitUint(reader);
128     Объявляет — CpuProfilerScopeEvent scopeEvent = new(timestamp, true, (uint?)specId);
129     Вызывает ScopeEvents.Add(scopeEvent)
132   Иначе
133     Объявляет — CpuProfilerScopeEvent scopeEvent = new(timestamp, false, null);
134     Вызывает ScopeEvents.Add(scopeEvent)
```

<a id="sym-16883"></a>

## Write

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 139 · method

```
Write()
```

AST · строки 139–179

```
141 Объявляет — List<MemoryStream> streams = [];
142 Объявляет — MemoryStream stream = new();
143 Объявляет — BinaryWriter writer = new(stream);
144 Вызывает streams.Add(stream)
146 Объявляет — ulong lastAbsTimestamp = 0;
147 Перебор — foreach (CpuProfilerScopeEvent scope in ScopeEvents)
149   Объявляет — ulong timestamp;
150   Если lastAbsTimestamp == 0
152     Записывает в timestamp значение scope.Timestamp
155   Иначе
156     Записывает в timestamp значение (scope.Timestamp - lastAbsTimestamp) / _cycleFrequency
158   Записывает в lastAbsTimestamp значение scope.Timestamp
160   Вызывает TraceUtils.Write7BitUint(writer, EncodeTimestamp(timestamp, scope.IsEnterScope))
161   Если scope.IsEnterScope
163     Вызывает TraceUtils.Write7BitUint(writer, (ulong)scope.SpecId!)
167   Если stream.Position > 250
169     Вызывает writer.Close()
170     Записывает в stream значение new MemoryStream()
171     Записывает в writer значение new BinaryWriter(stream)
172     Записывает в lastAbsTimestamp значение 0
176 Вызывает writer.Close()
178 Возвращает [.. streams.Select(x => x.ToArray())]
```

<a id="sym-16884"></a>

## EncodeTimestamp

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 181 · method

```
EncodeTimestamp(ulong timestamp, bool isScopeEnter)
```

AST · строки 181–185

```
183 Объявляет — ulong value = (timestamp << 1) | (uint)(isScopeEnter ? 1 : 0);
184 Возвращает value
```

<a id="sym-16885"></a>

## DecodeTimestamp

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/CpuProfiler.cs, строка 187 · method

```
DecodeTimestamp(ulong value)
```

AST · строки 187–192

```
189 Объявляет — bool isScopeEnter = (value & 1) != 0;
190 Объявляет — ulong timestamp = value >> 1;
191 Возвращает (timestamp, isScopeEnter)
```

<a id="sym-16886"></a>

## DiagnosticsSession2Event

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Diagnostics.cs, строка 25 · method

```
DiagnosticsSession2Event(string platform, string appName, string commandLine, string branch, string buildVersion, int changeList, int configurationType, int targetType)
```

Границы Ctags · строки 25–40

```
27 Объявляет — Field[] fields = [ Field.FromString(platform), Field.FromString(appName), Field.FromString(commandLine), Field.FromString(branch), Field.FromString(buildVersion), Field.FromInt(changeList), Field.FromInt(configurationType), Field.FromInt(targetType), ];
39 Записывает в _genericEvent значение new GenericEvent(0, fields, EventType)
```

<a id="sym-16887"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Diagnostics.cs, строка 42 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 42–46

```
44 Вызывает new TraceImportantEventHeader(uid, _genericEvent.Size).Serialize(writer)
45 Вызывает _genericEvent.Serialize(uid, writer)
```

<a id="sym-16888"></a>

## GetArray

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 17 · method

```
GetArray()
```

AST · строки 17–20

```
19 Возвращает _array
```

<a id="sym-16889"></a>

## Field

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 22 · method

```
Field(bool value)
```

Границы Ctags · строки 22–22

```
22 Записывает в Bool значение value
```

<a id="sym-16890"></a>

## Field

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 23 · method

```
Field(int value)
```

Границы Ctags · строки 23–23

```
23 Записывает в Int значение value
```

<a id="sym-16891"></a>

## Field

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 24 · method

```
Field(long value)
```

Границы Ctags · строки 24–24

```
24 Записывает в Long значение value
```

<a id="sym-16892"></a>

## Field

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 25 · method

```
Field(float value)
```

Границы Ctags · строки 25–25

```
25 Записывает в Float значение value
```

<a id="sym-16893"></a>

## Field

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 26 · method

```
Field(double value)
```

Границы Ctags · строки 26–26

```
26 Записывает в Float значение value
```

<a id="sym-16894"></a>

## Field

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 27 · method

```
Field(string value)
```

Границы Ctags · строки 27–27

```
27 Записывает в String значение value
```

<a id="sym-16895"></a>

## Field

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 28 · method

```
Field(byte[] value)
```

Границы Ctags · строки 28–28

```
28 Записывает в _array значение value
```

<a id="sym-16896"></a>

## FromInt

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 30 · method

```
FromInt(int value)
```

AST · строки 30–30

```
30 Результат выражения — new(value)
```

<a id="sym-16897"></a>

## FromLong

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 31 · method

```
FromLong(long value)
```

AST · строки 31–31

```
31 Результат выражения — new(value)
```

<a id="sym-16898"></a>

## FromFloat

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 32 · method

```
FromFloat(float value)
```

AST · строки 32–32

```
32 Результат выражения — new(value)
```

<a id="sym-16899"></a>

## FromDouble

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 33 · method

```
FromDouble(double value)
```

AST · строки 33–33

```
33 Результат выражения — new(value)
```

<a id="sym-16900"></a>

## FromString

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 34 · method

```
FromString(string value)
```

AST · строки 34–34

```
34 Результат выражения — new(value)
```

<a id="sym-16901"></a>

## GetFields

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 45 · method

```
GetFields()
```

AST · строки 45–45

```
45 Результат выражения — _fields
```

<a id="sym-16902"></a>

## GenericEvent

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 49 · method

```
GenericEvent(uint serial, Field[] fields, EventType eventType)
```

Границы Ctags · строки 49–54

```
51 Записывает в Serial значение serial
52 Записывает в _fields значение fields
53 Записывает в _eventType значение eventType
```

<a id="sym-16903"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 102 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 102–212

```
104 Если _eventType.HasSerial
106   Объявляет — byte serialLow = (byte)(Serial & 0xFF);
107   Вызывает writer.Write(serialLow)
108   Вызывает writer.Write(BinaryReaderExtensions.GetHighWord(Serial))
111 Цикл — for (int i = 0; i < _eventType.Fields.Count; i++)
113   Объявляет — EventTypeField fieldType = _eventType.Fields[i];
115   Если fieldType.TypeInfo == EventTypeField.TypeInt8
117     Вызывает writer.Write((byte)_fields[i].Int!)
119   Иначе
119     Если fieldType.TypeInfo == EventTypeField.TypeInt16
121       Вызывает writer.Write((ushort)_fields[i].Int!)
123     Иначе
123       Если fieldType.TypeInfo == EventTypeField.TypeInt32
125         Вызывает writer.Write((uint)_fields[i].Int!)
127       Иначе
127         Если fieldType.TypeInfo == EventTypeField.TypeInt64
129           Вызывает writer.Write((ulong)_fields[i].Long!)
131         Иначе
131           Если fieldType.TypeInfo == EventTypeField.TypePointer
133             Вызывает writer.Write((ulong)_fields[i].Long!)
135           Иначе
135             Если fieldType.TypeInfo == EventTypeField.TypeFloat32
137               Вызывает writer.Write((float)_fields[i].Float!)
139             Иначе
139               Если fieldType.TypeInfo == EventTypeField.TypeFloat64
141                 Вызывает writer.Write((double)_fields[i].Float!)
143               Иначе
143                 Если fieldType.TypeInfo == EventTypeField.TypeAnsiString
146                 Иначе
146                   Если fieldType.TypeInfo == EventTypeField.TypeWideString
149                   Иначе
149                     Если fieldType.TypeInfo == EventTypeField.TypeArray
152                     Иначе
152                       Если fieldType.TypeInfo == EventTypeField.TypeBool
154                         Вызывает writer.Write(_fields[i].Bool!.Value ? (byte)1 : (byte)0)
157                       Иначе
158                         Выбрасывает исключение — throw new Exception($"Found unknown TypeInfo {fieldType.TypeInfo}");
162 Если _eventType.MaybeHasAux()
164   Цикл — for (int i = 0; i < _eventType.Fields.Count; i++)
166     Объявляет — EventTypeField fieldType = _eventType.Fields[i];
168     Если fieldType.Size > 0
170       Переходит к следующей итерации — continue;
173     Объявляет — ushort auxUid = PredefinedEventUid.AuxData;
174     Если !_eventType.IsImportant()
177       Записывает в auxUid значение (ushort)(auxUid << 1)
180     Объявляет — byte[] data;
181     Если fieldType.TypeInfo == EventTypeField.TypeAnsiString
183       Записывает в data значение Encoding.ASCII.GetBytes(_fields[i].String!)
185     Иначе
185       Если fieldType.TypeInfo == EventTypeField.TypeWideString
187         Записывает в data значение Encoding.Unicode.GetBytes(_fields[i].String!)
190       Иначе
191         Записывает в data значение _fields[i].GetArray()!
194     Объявляет — uint auxHeader = 0;
195     Записывает в auxHeader значение SetBits(auxHeader, auxUid, 0, 8)
196     Записывает в auxHeader значение SetBits(auxHeader, (uint)i, 8, 5)
197     Записывает в auxHeader значение SetBits(auxHeader, (uint)data.Length, 13, 19)
199     Вызывает writer.Write(auxHeader)
200     Вызывает writer.Write(data)
203   Объявляет — ushort auxDataTerminalUid = PredefinedEventUid.AuxDataTerminal;
205   Если !_eventType.IsImportant()
208     Записывает в auxDataTerminalUid значение (ushort)(auxDataTerminalUid << 1)
210   Вызывает writer.Write((byte)auxDataTerminalUid)
```

<a id="sym-16904"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 215 · method

```
Deserialize(ushort uid, BinaryReader reader, EventType eventType)
```

AST · строки 215–325

```
217 Объявляет — Field[] fields = new Field[eventType.Fields.Count];
218 Объявляет — uint serial = 0;
220 Если !eventType.IsNoSync() && !eventType.IsImportant()
223   Объявляет — byte serialLow = reader.ReadByte();
224   Объявляет — ushort serialHigh = reader.ReadUInt16();
225   Записывает в serial значение serialLow | ((uint)serialHigh << 16)
228 Цикл — for (int i = 0; i < eventType.Fields.Count; i++)
230   Объявляет — EventTypeField fieldType = eventType.Fields[i];
232   Если fieldType.TypeInfo == EventTypeField.TypeInt8
234     Записывает в fields[i] значение Field.FromInt(reader.ReadByte())
236   Иначе
236     Если fieldType.TypeInfo == EventTypeField.TypeInt16
238       Записывает в fields[i] значение Field.FromInt(reader.ReadUInt16())
240     Иначе
240       Если fieldType.TypeInfo == EventTypeField.TypeInt32
242         Записывает в fields[i] значение Field.FromInt((int)reader.ReadUInt32())
244       Иначе
244         Если fieldType.TypeInfo == EventTypeField.TypeInt64
246           Записывает в fields[i] значение Field.FromLong((long)reader.ReadUInt64())
248         Иначе
248           Если fieldType.TypeInfo == EventTypeField.TypePointer
250             Записывает в fields[i] значение Field.FromLong((long)reader.ReadUInt64())
252           Иначе
252             Если fieldType.TypeInfo == EventTypeField.TypeFloat32
254               Записывает в fields[i] значение Field.FromFloat(reader.ReadSingle())
256             Иначе
256               Если fieldType.TypeInfo == EventTypeField.TypeFloat64
258                 Записывает в fields[i] значение Field.FromDouble(reader.ReadDouble())
260               Иначе
260                 Если fieldType.TypeInfo == EventTypeField.TypeAnsiString
263                 Иначе
263                   Если fieldType.TypeInfo == EventTypeField.TypeWideString
266                   Иначе
266                     Если fieldType.TypeInfo == EventTypeField.TypeArray
269                     Иначе
269                       Если fieldType.TypeInfo == EventTypeField.TypeBool
271                         Записывает в fields[i] значение Field.FromBool(reader.ReadByte() == 1)
274                       Иначе
275                         Выбрасывает исключение — throw new Exception($"Found unknown TypeInfo {fieldType.TypeInfo}");
279 Если eventType.MaybeHasAux()
281   Цикл — for (; ; )
283     Объявляет — ushort auxUid = reader.ReadByte();
284     Если !eventType.IsImportant()
287       Записывает в auxUid значение (ushort)(auxUid >> 1)
290     Если auxUid == PredefinedEventUid.AuxData
292       Обновляет reader.BaseStream.Position операцией -= с 1
293       Объявляет — uint auxHeader = reader.ReadUInt32();
295       Объявляет — int fieldIndex = (int)ReadBits(auxHeader, 8, 5);
296       Объявляет — uint size = ReadBits(auxHeader, 13, 19);
298       Объявляет — byte[] auxData = reader.ReadBytesStrict((int)size);
300       Если eventType.Fields[fieldIndex].TypeInfo == EventTypeField.TypeAnsiString
302         Записывает в fields[fieldIndex] значение Field.FromString(Encoding.ASCII.GetString(auxData))
304       Иначе
304         Если eventType.Fields[fieldIndex].TypeInfo == EventTypeField.TypeWideString
306           Записывает в fields[fieldIndex] значение Field.FromString(Encoding.Unicode.GetString(auxData))
309         Иначе
310           Записывает в fields[fieldIndex] значение Field.FromArray(auxData)
313     Иначе
313       Если auxUid == PredefinedEventUid.AuxDataTerminal
315         Выходит из ближайшего цикла или switch — break;
318       Иначе
319         Выбрасывает исключение — throw new Exception($"Invalid AuxUid found: {auxUid} / 0x{auxUid:X4}");
324 Возвращает new GenericEvent(serial, fields, eventType)
```

<a id="sym-16905"></a>

## SetBits

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 327 · method

```
SetBits(uint word, uint value, int pos, int size)
```

AST · строки 327–333

```
329 Объявляет — uint mask = (((uint)1 << size) - 1) << pos;
330 Обновляет word операцией &= с ~mask
331 Обновляет word операцией |= с (value << pos) & mask
332 Возвращает word
```

<a id="sym-16906"></a>

## ReadBits

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 335 · method

```
ReadBits(uint word, int pos, int size)
```

AST · строки 335–339

```
337 Объявляет — uint mask = (((uint)1 << size) - 1) << pos;
338 Возвращает (word & mask) >> pos
```

<a id="sym-16907"></a>

## DeserializeAuxHeader

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 341 · method

```
DeserializeAuxHeader(uint header)
```

AST · строки 341–347

```
343 Объявляет — ushort uid = (ushort)ReadBits(header, 0, 8);
344 Объявляет — int fieldIndex = (int)ReadBits(header, 8, 5);
345 Объявляет — int size = (int)ReadBits(header, 13, 19);
346 Возвращает (uid, fieldIndex, size)
```

<a id="sym-16908"></a>

## SerializeAuxHeader

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/GenericEvent.cs, строка 349 · method

```
SerializeAuxHeader(ushort uid, int fieldIndex, int size)
```

AST · строки 349–356

```
351 Объявляет — uint header = 0;
352 Записывает в header значение SetBits(header, uid, 0, 8)
353 Записывает в header значение SetBits(header, (uint)fieldIndex, 8, 5)
354 Записывает в header значение SetBits(header, (uint)size, 13, 19)
355 Возвращает header
```

<a id="sym-16909"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Logging.cs, строка 20 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 20–23

```
22 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16910"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Memory.cs, строка 16 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 16–19

```
18 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-16911"></a>

## ToOctalByte

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 50 · method

```
ToOctalByte(string Value)
```

AST · строки 50–53

```
52 Возвращает (byte)Convert.ToInt32(Value, 8)
```

<a id="sym-16912"></a>

## TypeInfoToString

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 55 · method

```
TypeInfoToString(byte ByteInfo)
```

AST · строки 55–113

```
57 Если ByteInfo == TypeInt8
59   Возвращает "int8"
62 Если ByteInfo == TypeInt16
64   Возвращает "int16"
67 Если ByteInfo == TypeInt32
69   Возвращает "int32"
72 Если ByteInfo == TypeInt64
74   Возвращает "int64"
77 Если ByteInfo == TypePointer
79   Возвращает "ptr"
82 Если ByteInfo == TypeFloat32
84   Возвращает "float32"
87 Если ByteInfo == TypeFloat64
89   Возвращает "float64"
92 Если ByteInfo == TypeAnsiString
94   Возвращает "ansi_str"
97 Если ByteInfo == TypeWideString
99   Возвращает "wide_str"
102 Если ByteInfo == TypeArray
104   Возвращает "array"
107 Если ByteInfo == TypeBool
109   Возвращает "bool"
112 Выбрасывает исключение — throw new Exception($"Unable to convert type info {ByteInfo} to string");
```

<a id="sym-16913"></a>

## EventTypeField

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 115 · method

```
EventTypeField(ushort Offset, ushort Size, byte TypeInfo, byte NameSize)
```

Границы Ctags · строки 115–122

```
117 Записывает в this.Offset значение Offset
118 Записывает в this.Size значение Size
119 Записывает в this.TypeInfo значение TypeInfo
120 Записывает в this.NameSize значение NameSize
121 Вызывает ValidateSize()
```

<a id="sym-16914"></a>

## EventTypeField

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 124 · method

```
EventTypeField(ushort Offset, ushort Size, byte TypeInfo, string Name)
```

Границы Ctags · строки 124–131

```
126 Записывает в this.Offset значение Offset
127 Записывает в this.Size значение Size
128 Записывает в this.TypeInfo значение TypeInfo
129 Вызывает SetName(Name)
130 Вызывает ValidateSize()
```

<a id="sym-16915"></a>

## IsArray

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 133 · method

```
IsArray()
```

AST · строки 133–136

```
135 Возвращает (TypeInfo & Field_Array) != 0
```

<a id="sym-16916"></a>

## IsAuxData

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 138 · method

```
IsAuxData()
```

AST · строки 138–141

```
140 Возвращает IsArray()
```

<a id="sym-16917"></a>

## SetName

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 143 · method

```
SetName(string Name)
```

AST · строки 143–147

```
145 Записывает в NameSize значение (byte)Encoding.UTF8.GetBytes(Name).Length
146 Записывает в this.Name значение Name
```

<a id="sym-16918"></a>

## ValidateSize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 149 · method

```
ValidateSize()
```

AST · строки 149–159

```
151 Если TypeInfo == TypeAnsiString || TypeInfo == TypeWideString || TypeInfo == TypeArray
153   Если Size != 0
156     Выбрасывает исключение — throw new ArgumentException("Array-based field must have a size of 0");
```

<a id="sym-16919"></a>

## ToString

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 161 · method

```
ToString()
```

AST · строки 161–164

```
163 Возвращает $"Field({Name} Offset={Offset} Size={Size} Type={TypeInfoToString(TypeInfo)} TypeInfo={TypeInfo})"
```

<a id="sym-16920"></a>

## EventType

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 184 · method

```
EventType(ushort newEventUid, string loggerName, string eventName, byte flags, List<EventTypeField> fields)
```

Границы Ctags · строки 184–192

```
186 Записывает в NewEventUid значение newEventUid
187 Записывает в LoggerName значение loggerName
188 Записывает в EventName значение eventName
189 Записывает в Flags значение flags
190 Записывает в Fields значение fields
191 Обновляет _eventSize операцией += с Fields.Sum(f => f.Size)
```

<a id="sym-16921"></a>

## EventType

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 194 · method

```
EventType(string loggerName, string eventName, byte flags)
```

Границы Ctags · строки 194–201

```
196 Записывает в NewEventUid значение 0
197 Записывает в LoggerName значение loggerName
198 Записывает в EventName значение eventName
199 Записывает в Flags значение flags
200 Записывает в Fields значение []
```

<a id="sym-16922"></a>

## WellKnown

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 203 · method

```
WellKnown(ushort uid, string name)
```

AST · строки 203–206

```
205 Возвращает new EventType(uid, "WellKnown", name, 0, [])
```

<a id="sym-16923"></a>

## Self

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 208 · method

```
Self()
```

AST · строки 208–211

```
210 Возвращает new EventType(0, "EventType", "Self", 0, [])
```

<a id="sym-16924"></a>

## AddEventType

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 213 · method

```
AddEventType(ushort offset, ushort size, byte typeInfo, string name)
```

AST · строки 213–218

```
215 Объявляет — EventTypeField field = new(offset, size, typeInfo, name);
216 Вызывает Fields.Add(field)
217 Обновляет _eventSize операцией += с field.Size
```

<a id="sym-16925"></a>

## IsWellKnown

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 220 · method

```
IsWellKnown()
```

AST · строки 220–223

```
222 Возвращает NewEventUid < PredefinedEventUid.WellKnownNum
```

<a id="sym-16926"></a>

## IsImportant

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 225 · method

```
IsImportant()
```

AST · строки 225–228

```
227 Возвращает (Flags & FlagImportant) != 0
```

<a id="sym-16927"></a>

## MaybeHasAux

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 230 · method

```
MaybeHasAux()
```

AST · строки 230–233

```
232 Возвращает (Flags & FlagMaybeHasAux) != 0
```

<a id="sym-16928"></a>

## IsNoSync

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 235 · method

```
IsNoSync()
```

AST · строки 235–238

```
237 Возвращает (Flags & FlagNoSync) != 0
```

<a id="sym-16929"></a>

## GetEventSize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 249 · method

```
GetEventSize()
```

AST · строки 249–252

```
251 Возвращает (ushort)_eventSize
```

<a id="sym-16930"></a>

## ToString

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 254 · method

```
ToString()
```

AST · строки 254–257

```
256 Возвращает $"EventType({Name})"
```

<a id="sym-16931"></a>

## ToStringDetailed

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 259 · method

```
ToStringDetailed()
```

AST · строки 259–280

```
261 Объявляет — string fieldText = String.Join(',', Fields.Select(x => x.ToString()));
262 Объявляет — string flagText = "";
263 Если IsImportant()
265   Обновляет flagText операцией += с ",Important"
268 Если MaybeHasAux()
270   Обновляет flagText операцией += с ",MaybeHasAux"
273 Если IsNoSync()
275   Обновляет flagText операцией += с ",NoSync"
278 Записывает в flagText значение flagText.Trim(',')
279 Возвращает $"EventType(Uid={NewEventUid} {LoggerName} {EventName} Flags={flagText} FlagRaw={Flags} Fields={fieldText})"
```

<a id="sym-16932"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 300 · method

```
GetHashCode()
```

AST · строки 300–303

```
302 Возвращает HashCode.Combine(NewEventUid, LoggerName, EventName, Flags)
```

<a id="sym-16933"></a>

## Equals

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 305 · method

```
Equals(EventType other)
```

AST · строки 305–308

```
307 Возвращает NewEventUid == other.NewEventUid && LoggerName == other.LoggerName && EventName == other.EventName && Flags == other.Flags
```

<a id="sym-16934"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 330 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 330–358

```
332 Вызывает new TraceImportantEventHeader(PredefinedEventUid.NewEvent, (ushort)(Size - TraceImportantEventHeader.HeaderSize)).Serialize(writer)
334 Объявляет — byte[] loggerNameBytes = Encoding.UTF8.GetBytes(LoggerName);
335 Объявляет — byte[] eventNameBytes = Encoding.UTF8.GetBytes(EventName);
337 Вызывает writer.Write(uid)
338 Вызывает writer.Write((byte)Fields.Count)
339 Вызывает writer.Write(Flags)
340 Вызывает writer.Write((byte)loggerNameBytes.Length)
341 Вызывает writer.Write((byte)eventNameBytes.Length)
343 Перебор — foreach (EventTypeField field in Fields)
345   Вызывает writer.Write(field.Offset)
346   Вызывает writer.Write(field.Size)
347   Вызывает writer.Write(field.TypeInfo)
348   Вызывает writer.Write(field.NameSize)
351 Вызывает writer.Write(loggerNameBytes)
352 Вызывает writer.Write(eventNameBytes)
354 Перебор — foreach (EventTypeField field in Fields)
356   Вызывает writer.Write(Encoding.UTF8.GetBytes(field.Name))
```

<a id="sym-16935"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/NewEvent.cs, строка 360 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 360–388

```
362 Объявляет — ushort newEventUid = reader.ReadUInt16();
363 Объявляет — byte fieldCount = reader.ReadByte();
364 Объявляет — byte flags = reader.ReadByte();
365 Объявляет — byte loggerNameSize = reader.ReadByte();
366 Объявляет — byte eventNameSize = reader.ReadByte();
368 Объявляет — EventTypeField[] fields = new EventTypeField[fieldCount];
370 Цикл — for (int i = 0; i < fieldCount; i++)
372   Объявляет — ushort offset = reader.ReadUInt16();
373   Объявляет — ushort size = reader.ReadUInt16();
374   Объявляет — byte typeInfo = reader.ReadByte();
375   Объявляет — byte nameSize = reader.ReadByte();
376   Записывает в fields[i] значение new EventTypeField(offset, size, typeInfo, nameSize)
379 Объявляет — string loggerName = Encoding.UTF8.GetString(reader.ReadBytesStrict(loggerNameSize));
380 Объявляет — string eventName = Encoding.UTF8.GetString(reader.ReadBytesStrict(eventNameSize));
382 Цикл — for (int i = 0; i < fieldCount; i++)
384   Вызывает fields[i].SetName(Encoding.UTF8.GetString(reader.ReadBytesStrict(fields[i].NameSize)))
387 Возвращает (newEventUid, new EventType(newEventUid, loggerName, eventName, flags, [.. fields]))
```

<a id="sym-16936"></a>

## TraceNewTraceEvent

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Trace.cs, строка 25 · method

```
TraceNewTraceEvent(ulong startCycle, ulong cycleFrequency, ushort endian, byte pointerSize)
```

Границы Ctags · строки 25–31

```
27 Записывает в StartCycle значение startCycle
28 Записывает в CycleFrequency значение cycleFrequency
29 Записывает в Endian значение endian
30 Записывает в PointerSize значение pointerSize
```

<a id="sym-16937"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Trace.cs, строка 33 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 33–40

```
35 Вызывает new TraceImportantEventHeader(uid, EventType.GetEventSize()).Serialize(writer)
36 Вызывает writer.Write(StartCycle)
37 Вызывает writer.Write(CycleFrequency)
38 Вызывает writer.Write(Endian)
39 Вызывает writer.Write(PointerSize)
```

<a id="sym-16938"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Trace.cs, строка 42 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 42–49

```
44 Объявляет — ulong startCycle = reader.ReadUInt64();
45 Объявляет — ulong cycleFrequency = reader.ReadUInt64();
46 Объявляет — ushort endian = reader.ReadUInt16();
47 Объявляет — byte pointerSize = reader.ReadByte();
48 Возвращает new TraceNewTraceEvent(startCycle, cycleFrequency, endian, pointerSize)
```

<a id="sym-16939"></a>

## TraceThreadInfoEvent

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Trace.cs, строка 66 · method

```
TraceThreadInfoEvent(int threadId, int systemId, int sortHint, string name)
```

Границы Ctags · строки 66–77

```
68 Объявляет — Field[] fields = [ Field.FromInt((int) threadId), Field.FromInt((int) systemId), Field.FromInt((int) sortHint), Field.FromString(name), ];
76 Записывает в _genericEvent значение new GenericEvent(0, fields, EventType)
```

<a id="sym-16940"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Events/Trace.cs, строка 79 · method

```
Serialize(ushort uid, BinaryWriter writer)
```

AST · строки 79–83

```
81 Вызывает new TraceImportantEventHeader(uid, _genericEvent.Size).Serialize(writer)
82 Вызывает _genericEvent.Serialize(uid, writer)
```

<a id="sym-16941"></a>

## UnrealInsightsReader

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Reader.cs, строка 40 · method

```
UnrealInsightsReader()
```

Границы Ctags · строки 40–44

```
42 Записывает в EventTypes[PredefinedEventUid.EnterScope_T] значение new EnterScopeEventTimestamp(0).Type
43 Записывает в EventTypes[PredefinedEventUid.LeaveScope_T] значение new LeaveScopeEventTimestamp(0).Type
```

<a id="sym-16942"></a>

## Read

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Reader.cs, строка 46 · method

```
Read(Stream stream)
```

AST · строки 46–74

```
48 Объявляет — using BinaryReader reader = new(stream);
49 Вызывает StreamHeader.Deserialize(reader)
51 Объявляет — Dictionary<ushort, MemoryStream> threadStreams = Demux(reader);
52 Вызывает reader.EnsureEntireStreamIsConsumed()
54 Вложенное определение — void ReadThreadStream(ushort threadId)
65 Вызывает ReadThreadStream(TransportPacket.ThreadIdEvents)
68 Вызывает ReadThreadStream(TransportPacket.ThreadIdImportants)
70 Перебор — foreach (ushort threadId in threadStreams.Keys)
72   Вызывает ReadThreadStream(threadId)
```

<a id="sym-16943"></a>

## Demux

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Reader.cs, строка 84 · method

```
Demux(BinaryReader reader)
```

AST · строки 84–106

```
86 Объявляет — Dictionary<ushort, MemoryStream> threadStreams = [];
87 Цикл с условием — while (reader.BaseStream.Position < reader.BaseStream.Length)
89   Объявляет — TransportPacket packet = TransportPacket.Deserialize(reader);
91   Если !threadStreams.TryGetValue(packet.GetThreadId(), out MemoryStream? threadStream)
93     Записывает в threadStream значение new MemoryStream(5 * 1024 * 1024)
94     Записывает в threadStreams[packet.GetThreadId()] значение threadStream
97   Вызывает threadStream.Write(packet.GetData())
98   Операция — NumTransportPacketsRead++
100 Вызывает reader.EnsureEntireStreamIsConsumed()
103 Вызывает threadStreams.Values.ToList().ForEach(ms => ms.Position = 0)
105 Возвращает threadStreams
```

<a id="sym-16944"></a>

## ReadEvents

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Reader.cs, строка 108 · method

```
ReadEvents(int threadId, BinaryReader reader)
```

AST · строки 108–171

```
110 Объявляет — List<ITraceEvent> eventsRead = [];
111 Цикл с условием — while (reader.BaseStream.Position != reader.BaseStream.Length)
113   Объявляет — ushort uid;
114   Если threadId == TransportPacket.ThreadIdEvents || threadId == TransportPacket.ThreadIdImportants
116     Записывает в uid значение reader.ReadUInt16()
117     Вызывает reader.ReadUInt16()
120   Иначе
121     Записывает в uid значение reader.ReadPackedUid(out _)
124   Если uid >= PredefinedEventUid.WellKnownNum
126     Если !EventTypes.TryGetValue(uid, out EventType? eventType)
128       Выбрасывает исключение — throw new Exception($"No event type registered for UID {uid} / 0x{uid:X4}");
131     Объявляет — GenericEvent @event = GenericEvent.Deserialize(uid, reader, eventType);
132     Вызывает eventsRead.Add(@event)
135   Иначе
136     Выбор ветви — switch (uid)
137       Операция — { case PredefinedEventUid.NewEvent: if (threadId != TransportPacket.ThreadIdEvents) { throw new Exception("NewEvents are only allowed on thread ID " + TransportPacket.ThreadIdEvents); } (ushort newEventUid, EventType newEvent) = EventType.Deserialize(reader); EventTypes[newEventUid] = newEvent; break; case PredefinedEventUid.EnterScope: break; case PredefinedEventUid.LeaveScope: break; case PredefinedEventUid.EnterScope_T: reader.BaseStream.Position -= 1; // Reset so UID can be read inside event's deserialize method
							eventsRead.Add(EnterScopeEventTimestamp.Deserialize(reader));
							break;

						case PredefinedEventUid.LeaveScope_T:
							reader.BaseStream.Position -= 1; // Reset so UID can be read inside event's deserialize method eventsRead.Add(LeaveScopeEventTimestamp.Deserialize(reader)); break; default: throw new Exception($"Cannot handle unknown UID {uid}/0x{uid:X4}"); }
170 Возвращает eventsRead
```

<a id="sym-16945"></a>

## GetEventsPerUid

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Reader.cs, строка 173 · method

```
GetEventsPerUid()
```

AST · строки 173–192

```
175 Объявляет — Dictionary<ushort, List<ITraceEvent>> eventsPerUid = [];
177 Перебор — foreach ((ushort _, List<ITraceEvent> threadEvents) in EventsPerThread)
179   Перебор — foreach (ITraceEvent @event in threadEvents)
181     Объявляет — ushort uid = EventTypes.First(x => @event.Type.Name == x.Value.Name).Key;
182     Если !eventsPerUid.TryGetValue(uid, out List<ITraceEvent>? events)
184       Записывает в events значение []
185       Записывает в eventsPerUid[uid] значение events
187     Вызывает events.Add(@event)
191 Возвращает eventsPerUid
```

<a id="sym-16946"></a>

## PrintEventSummary

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Reader.cs, строка 194 · method

```
PrintEventSummary()
```

AST · строки 194–200

```
196 Перебор — foreach ((ushort uid, List<ITraceEvent> events) in GetEventsPerUid())
198   Вызывает Console.WriteLine($"{uid,4} {EventTypes[uid].Name,-45} {events.Count}")
```

<a id="sym-16947"></a>

## StreamHeader

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/StreamHeader.cs, строка 21 · method

```
StreamHeader()
```

Границы Ctags · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-16948"></a>

## Default

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/StreamHeader.cs, строка 25 · method

```
Default()
```

AST · строки 25–32

```
27 Объявляет — StreamHeader handshake = new();
28 Записывает в handshake._magicFourCc значение MagicTrc
29 Записывает в handshake._transportVersion значение 3
30 Записывает в handshake._protocolVersion значение 5
31 Возвращает handshake
```

<a id="sym-16949"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/StreamHeader.cs, строка 34 · method

```
Serialize(BinaryWriter writer)
```

AST · строки 34–53

```
36 Если _magicFourCc != MagicTrc && _magicFourCc != MagicTrc2
38   Выбрасывает исключение — throw new ArgumentException("Only support magic number TRCE and TRC2");
40 Вызывает writer.Write(_magicFourCc)
41 Если _magicFourCc == MagicTrc2
43   Если _metadataSize != 4
45     Выбрасывает исключение — throw new ArgumentException("Only support metadata size of 4 bytes (got " + _metadataSize + ")");
47   Вызывает writer.Write(_metadataSize)
48   Вызывает writer.Write(_metadataField0)
49   Вызывает writer.Write(_controlPort)
51 Вызывает writer.Write(_transportVersion)
52 Вызывает writer.Write(_protocolVersion)
```

<a id="sym-16950"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/StreamHeader.cs, строка 55 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 55–79

```
57 Объявляет — StreamHeader header = new();
58 Записывает в header._magicFourCc значение reader.ReadUInt32()
59 Если header._magicFourCc != MagicTrc && header._magicFourCc != MagicTrc2
61   Выбрасывает исключение — throw new ArgumentException("Only support magic number TRCE and TRC2");
64 Если header._magicFourCc == MagicTrc2
66   Записывает в header._metadataSize значение reader.ReadUInt16()
67   Если header._metadataSize != 4
69     Выбрасывает исключение — throw new ArgumentException("Only support metadata size of 4 bytes (got " + header._metadataSize + ")");
72   Записывает в header._metadataField0 значение reader.ReadUInt16()
73   Записывает в header._controlPort значение reader.ReadUInt16()
76 Записывает в header._transportVersion значение reader.ReadByte()
77 Записывает в header._protocolVersion значение reader.ReadByte()
78 Возвращает header
```

<a id="sym-16951"></a>

## Read7BitUint

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TraceUtils.cs, строка 9 · method

```
Read7BitUint(BinaryReader reader)
```

AST · строки 9–24

```
11 Объявляет — ulong value = 0;
12 Объявляет — ulong byteIndex = 0;
13 Объявляет — bool hasMoreBytes;
15 Тело цикла — do
17   Объявляет — byte byteValue = reader.ReadByte();
18   Записывает в hasMoreBytes значение (byteValue & 0x80) != 0
19   Обновляет value операцией |= с (ulong)(byteValue & 0x7f) << (int)(byteIndex * 7)
20   Операция — ++byteIndex
15 Условие продолжения — hasMoreBytes
23 Возвращает value
```

<a id="sym-16952"></a>

## Write7BitUint

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TraceUtils.cs, строка 26 · method

```
Write7BitUint(BinaryWriter writer, ulong value)
```

AST · строки 26–42

```
28 Объявляет — int numBytesWritten = 0;
29 Тело цикла — do
31   Объявляет — byte hasMoreBytesBit = (byte)(value > 0x7F ? 1 : 0);
32   Объявляет — byte hasMoreBytes = (byte)(hasMoreBytesBit << 7);
33   Объявляет — byte byteToWrite = (byte)((value & 0x7F) | hasMoreBytes);
35   Вызывает writer.Write(byteToWrite)
36   Обновляет value операцией >>= с 7
37   Операция — numBytesWritten++
29 Условие продолжения — value > 0
41 Возвращает numBytesWritten
```

<a id="sym-16953"></a>

## GetData

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 24 · method

```
GetData()
```

AST · строки 24–27

```
26 Возвращает _data
```

<a id="sym-16954"></a>

## TransportPacket

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 29 · method

```
TransportPacket()
```

Границы Ctags · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-16955"></a>

## IsEncoded

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 33 · method

```
IsEncoded()
```

AST · строки 33–36

```
35 Возвращает (ThreadIdAndMarkers & EncodedMarker) != 0
```

<a id="sym-16956"></a>

## IsPartial

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 38 · method

```
IsPartial()
```

AST · строки 38–41

```
40 Возвращает (ThreadIdAndMarkers & PartialMarker) != 0
```

<a id="sym-16957"></a>

## GetThreadId

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 43 · method

```
GetThreadId()
```

AST · строки 43–46

```
45 Возвращает (ushort)(ThreadIdAndMarkers & ThreadIdMask)
```

<a id="sym-16958"></a>

## IsNormalThread

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 48 · method

```
IsNormalThread(ushort threadId)
```

AST · строки 48–66

```
50 Если threadId == ThreadIdEvents
52   Возвращает false
55 Если threadId == ThreadIdInternal
57   Возвращает false
60 Если threadId == ThreadIdImportants
62   Возвращает false
65 Возвращает true
```

<a id="sym-16959"></a>

## Serialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 68 · method

```
Serialize(BinaryWriter writer, IEnumerable<(ushort, ITraceEvent)> events)
```

AST · строки 68–84

```
70 Объявляет — ushort totalSize = (ushort)events.Sum(x => { ITraceEvent @event = x.Item2; return @event.Size; });
75 Обновляет totalSize операцией += с 4
77 Вызывает writer.Write(totalSize)
78 Вызывает writer.Write(ThreadIdAndMarkers)
80 Перебор — foreach ((ushort uid, ITraceEvent @event) in events)
82   Вызывает @event.Serialize(uid, writer)
```

<a id="sym-16960"></a>

## ToString

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 86 · method

```
ToString()
```

AST · строки 86–89

```
88 Возвращает $"TransportPacket(ThreadId={GetThreadId()} PacketSize={PacketSize} IsEncoded={IsEncoded()} IsPartial={IsPartial()})"
```

<a id="sym-16961"></a>

## Create

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 91 · method

```
Create(ushort packetSize, ushort threadId)
```

AST · строки 91–97

```
93 Объявляет — TransportPacket packet = new();
94 Записывает в packet.PacketSize значение packetSize
95 Записывает в packet.ThreadIdAndMarkers значение threadId
96 Возвращает packet
```

<a id="sym-16962"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/TransportPacket.cs, строка 99 · method

```
Deserialize(BinaryReader reader)
```

AST · строки 99–115

```
101 Объявляет — TransportPacket packet = new();
102 Записывает в packet.PacketSize значение reader.ReadUInt16()
103 Записывает в packet.ThreadIdAndMarkers значение reader.ReadUInt16()
105 Объявляет — int headerSize = sizeof(ushort) + sizeof(ushort);
106 Если packet.IsEncoded()
108   Записывает в packet.DecodedSize значение reader.ReadUInt16()
109   Обновляет headerSize операцией += с sizeof(ushort)
112 Объявляет — int bytesToRead = packet.PacketSize - headerSize;
113 Записывает в packet._data значение reader.ReadBytesStrict(bytesToRead)
114 Возвращает packet
```

<a id="sym-16963"></a>

## UnrealInsightsWriter

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Writer.cs, строка 21 · method

```
UnrealInsightsWriter()
```

Границы Ctags · строки 21–36

```
23 Записывает в _threadToEvents[TransportPacket.ThreadIdEvents] значение []
25 Объявляет — EnterScopeEvent enterScopeEvent = new();
26 Вызывает RegisterEventType(PredefinedEventUid.EnterScope, enterScopeEvent.Type)
28 Объявляет — LeaveScopeEvent leaveScopeEvent = new();
29 Вызывает RegisterEventType(PredefinedEventUid.LeaveScope, leaveScopeEvent.Type)
31 Объявляет — EnterScopeEvent enterScopeTimestampEvent = new();
32 Вызывает RegisterEventType(PredefinedEventUid.EnterScope_T, enterScopeTimestampEvent.Type)
34 Объявляет — LeaveScopeEventTimestamp leaveScopeTimestampEvent = new(0);
35 Вызывает RegisterEventType(PredefinedEventUid.LeaveScope_T, leaveScopeTimestampEvent.Type)
```

<a id="sym-16964"></a>

## AddEvent

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Writer.cs, строка 38 · method

```
AddEvent(ushort threadId, ITraceEvent @event)
```

AST · строки 38–62

```
40 Если threadId == TransportPacket.ThreadIdEvents
42   Выбрасывает исключение — throw new ArgumentException("Cannot add events directly to new-event thread");
45 Под блокировкой — lock (_lock)
47   Если !_threadToEvents.TryGetValue(threadId, out List<ITraceEvent>? events)
49     Записывает в events значение []
50     Записывает в _threadToEvents[threadId] значение events
53   Если !_eventTypeToUids.ContainsKey(@event.Type)
55     Объявляет — ushort newUid = _uidCounter++;
56     Вызывает RegisterEventType(newUid, @event.Type)
57     Вызывает _threadToEvents[TransportPacket.ThreadIdEvents].Add(@event)
60   Вызывает events.Add(@event)
```

<a id="sym-16965"></a>

## RegisterEventType

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Writer.cs, строка 64 · method

```
RegisterEventType(ushort uid, EventType eventType)
```

AST · строки 64–68

```
66 Записывает в _uidToEventTypes[uid] значение eventType
67 Записывает в _eventTypeToUids[eventType] значение uid
```

<a id="sym-16966"></a>

## Write

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Writer.cs, строка 70 · method

```
Write(BinaryWriter writer)
```

AST · строки 70–87

```
72 Под блокировкой — lock (_lock)
74   Вызывает WriteHeader(writer)
75   Вызывает WriteThread(TransportPacket.ThreadIdImportants, writer)
77   Перебор — foreach (ushort threadId in _threadToEvents.Keys)
79     Если threadId == TransportPacket.ThreadIdEvents || threadId == TransportPacket.ThreadIdImportants
81       Переходит к следующей итерации — continue;
84     Вызывает WriteThread(threadId, writer)
```

<a id="sym-16967"></a>

## WriteHeader

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Writer.cs, строка 89 · method

```
WriteHeader(BinaryWriter writer)
```

AST · строки 89–100

```
91 Вызывает StreamHeader.Default().Serialize(writer)
92 Объявляет — TransportPacket transportPacket = TransportPacket.Create(0, 0);
93 Объявляет — IEnumerable<(ushort Uid, ITraceEvent Event)> newEvents = _threadToEvents[TransportPacket.ThreadIdEvents].Select(e => { ushort newEventUid = _eventTypeToUids[e.Type]; ITraceEvent myEventType = e.Type; return (newEventUid, myEventType); });
99 Вызывает transportPacket.Serialize(writer, newEvents)
```

<a id="sym-16968"></a>

## WriteThread

Source/Programs/Shared/EpicGames.Tracing/UnrealInsights/Writer.cs, строка 102 · method

```
WriteThread(ushort threadId, BinaryWriter writer)
```

AST · строки 102–110

```
104 Перебор — foreach (ITraceEvent @event in _threadToEvents[threadId])
106   Объявляет — ushort uid = _eventTypeToUids[@event.Type];
107   Объявляет — TransportPacket transportPacket = TransportPacket.Create(0, threadId);
108   Вызывает transportPacket.Serialize(writer, [(uid, @event)])
```

<a id="sym-16969"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/IBaseInterface.cs, строка 16 · method

```
GetHandle()
```

Явное объявление · строки 16–16

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16970"></a>

## IBaseInterface

Source/Programs/Shared/EpicGames.UBA/IBaseInterface.cs, строка 18 · method

```
IBaseInterface()
```

Границы Ctags · строки 18–21

```
20 Вызывает Utils.IsAvailable()
```

<a id="sym-16971"></a>

## FetchFromCacheResult

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 13 · method

```
FetchFromCacheResult(bool Success, List<string> LogLines)
```

Комментарий исходника

```
<summary>
Struct containing results from artifact fetch
</summary>
<param name="Success">Is set to true if succeeded in fetching artifacts</param>
<param name="LogLines">Contains log lines if any</param>
```

<a id="sym-16972"></a>

## Connect

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 27 · method

```
Connect(string host, int port, int desiredConnectionCount = 1)
```

Явное объявление · строки 27–27

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16973"></a>

## Disconnect

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 32 · method

```
Disconnect()
```

Явное объявление · строки 32–32

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16974"></a>

## PopulatePathHashes

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 37 · method

```
PopulatePathHashes()
```

Явное объявление · строки 37–37

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16975"></a>

## WriteToCache

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 49 · method

```
WriteToCache(uint bucket, nint processHandle, byte[] inputs, uint inputsSize, byte[] outputs, uint outputsSize)
```

Явное объявление · строки 49–49

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16976"></a>

## FetchFromCache

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 58 · method

```
FetchFromCache(ulong rootsHandle, uint bucket, ProcessStartInfo info)
```

Явное объявление · строки 58–58

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16977"></a>

## RequestServerShutdown

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 64 · method

```
RequestServerShutdown(string reason)
```

Явное объявление · строки 64–64

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16978"></a>

## CreateCacheClient

Source/Programs/Shared/EpicGames.UBA/ICacheClient.cs, строка 74 · method

```
CreateCacheClient(ISessionServer session, bool reportMissReason, string crypto = "", string hint = "")
```

AST · строки 74–77

```
76 Возвращает new CacheClientImpl(session, reportMissReason, crypto, hint)
```

<a id="sym-16979"></a>

## LoadConfig

Source/Programs/Shared/EpicGames.UBA/IConfig.cs, строка 17 · method

```
LoadConfig(string configFile)
```

AST · строки 17–20

```
19 Возвращает new ConfigImpl(configFile)
```

<a id="sym-16980"></a>

## AddValue

Source/Programs/Shared/EpicGames.UBA/IConfig.cs, строка 28 · method

```
AddValue(string table, string name, string value)
```

Комментарий исходника

```
<summary>
Load a config file
</summary>
<param name="table">The name of the table where the property is added</param>
<param name="name">The name of the property</param>
<param name="value">The value of the property</param>
```

<a id="sym-16981"></a>

## BeginScope

Source/Programs/Shared/EpicGames.UBA/ILogger.cs, строка 46 · method

```
BeginScope()
```

Явное объявление · строки 46–46

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16982"></a>

## EndScope

Source/Programs/Shared/EpicGames.UBA/ILogger.cs, строка 51 · method

```
EndScope()
```

Явное объявление · строки 51–51

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16983"></a>

## Log

Source/Programs/Shared/EpicGames.UBA/ILogger.cs, строка 58 · method

```
Log(LogEntryType type, string message)
```

Явное объявление · строки 58–58

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16984"></a>

## CreateLogger

Source/Programs/Shared/EpicGames.UBA/ILogger.cs, строка 66 · method

```
CreateLogger(Microsoft.Extensions.Logging.ILogger logger, bool makeGlobal)
```

AST · строки 66–76

```
68 Защищённый блок — try
70   Возвращает new LoggerImpl(logger, makeGlobal)
72   Обработчик исключения — catch
74     Возвращает new NullLogger()
```

<a id="sym-16985"></a>

## CreateNullLogger

Source/Programs/Shared/EpicGames.UBA/ILogger.cs, строка 81 · method

```
CreateNullLogger()
```

AST · строки 81–81

```
81 Результат выражения — new NullLogger()
```

<a id="sym-16986"></a>

## CreateProcessStartInfo

Source/Programs/Shared/EpicGames.UBA/IProcess.cs, строка 93 · method

```
CreateProcessStartInfo(ProcessStartInfo info, bool useExitedCallback)
```

AST · строки 93–96

```
95 Возвращает new ProcessStartInfoImpl(info, useExitedCallback)
```

<a id="sym-16987"></a>

## ExitedEventArgs

Source/Programs/Shared/EpicGames.UBA/IProcess.cs, строка 103 · method

```
ExitedEventArgs(IProcess process)
```

Границы Ctags с фрагментами · строки 103–134

```
108 Объявляет — public int ExitCode
108 Операция — { get; } = process.ExitCode
113 Объявляет — public string? ExecutingHost
113 Операция — { get; } = process.ExecutingHost
118 Объявляет — public List<string> LogLines
118 Операция — { get; } = process.LogLines
123 Объявляет — public TimeSpan TotalProcessorTime
123 Операция — { get; } = process.TotalProcessorTime
128 Объявляет — public TimeSpan TotalWallTime
128 Операция — { get; } = process.TotalWallTime
133 Объявляет — public object? UserData
133 Операция — { get; } = process.UserData
```

<a id="sym-16988"></a>

## ExitedEventHandler

Source/Programs/Shared/EpicGames.UBA/IProcess.cs, строка 146 · method

```
ExitedEventHandler(object sender, ExitedEventArgs e)
```

Явное объявление · строки 146–146

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-16989"></a>

## Cancel

Source/Programs/Shared/EpicGames.UBA/IProcess.cs, строка 192 · method

```
Cancel(bool terminate)
```

Явное объявление · строки 192–192

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16990"></a>

## CreateProcess

Source/Programs/Shared/EpicGames.UBA/IProcess.cs, строка 202 · method

```
CreateProcess(IntPtr handle, IProcessStartInfo info, ExitedEventHandler? exitedEventHandler, object? userData)
```

AST · строки 202–205

```
204 Возвращает new ProcessImpl(handle, info, exitedEventHandler, userData)
```

<a id="sym-16991"></a>

## Start

Source/Programs/Shared/EpicGames.UBA/IScheduler.cs, строка 117 · method

```
Start()
```

Комментарий исходника

```
<summary>
Start the scheduler. It will start processing enqueued processes straight away
</summary>
```

<a id="sym-16992"></a>

## EnqueueProcess

Source/Programs/Shared/EpicGames.UBA/IScheduler.cs, строка 122 · method

```
EnqueueProcess(ProcessStartInfo info, double weight, bool canDetour, bool canExecuteRemotely, bool canCrossArchitecture, bool canCrossPlatform, int[]? dependencies, byte[]? knownInputs, uint knownInputsCount, uint cacheBucket, uint memoryGroup, ulong predictedMemoryUsage, object userData)
```

Комментарий исходника

```
<summary>
Queue process.
</summary>
```

<a id="sym-16993"></a>

## Cancel

Source/Programs/Shared/EpicGames.UBA/IScheduler.cs, строка 127 · method

```
Cancel()
```

Комментарий исходника

```
<summary>
Cancel all active processes and skip queued ones
</summary>
```

<a id="sym-16994"></a>

## GetProcessWeightThatCanRunRemotelyNow

Source/Programs/Shared/EpicGames.UBA/IScheduler.cs, строка 137 · method

```
GetProcessWeightThatCanRunRemotelyNow(out double totalWeight, out double crossArchitecture, out double crossPlatform)
```

Комментарий исходника

```
<summary>
Accumulated weight of all processes that are Queued and can run right now (dependencies are done)
</summary>
```

<a id="sym-16995"></a>

## SetProcessFinishedCallback

Source/Programs/Shared/EpicGames.UBA/IScheduler.cs, строка 142 · method

```
SetProcessFinishedCallback(Func<IProcessFinishedInfo, ProcessFinishedResponse> processFinished)
```

Комментарий исходника

```
<summary>
Set callback for when process has finished
</summary>
```

<a id="sym-16996"></a>

## SetAllowDisableRemoteExecution

Source/Programs/Shared/EpicGames.UBA/IScheduler.cs, строка 147 · method

```
SetAllowDisableRemoteExecution()
```

Комментарий исходника

```
<summary>
Allows uba to disable remote execution if running out of processes that can execute remotely
</summary>
```

<a id="sym-16997"></a>

## CreateScheduler

Source/Programs/Shared/EpicGames.UBA/IScheduler.cs, строка 157 · method

```
CreateScheduler(ISessionServer session, IEnumerable<ICacheClient> cacheClients, IConfig config, int maxLocalProcessors, bool forceRemote)
```

AST · строки 157–160

```
159 Возвращает new SchedulerImpl(session, cacheClients, config, maxLocalProcessors, forceRemote)
```

<a id="sym-16998"></a>

## StartServer

Source/Programs/Shared/EpicGames.UBA/IServer.cs, строка 19 · method

```
StartServer(string ip = "", int port = -1, string crypto = "")
```

Явное объявление · строки 19–19

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-16999"></a>

## StopServer

Source/Programs/Shared/EpicGames.UBA/IServer.cs, строка 24 · method

```
StopServer()
```

Явное объявление · строки 24–24

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17000"></a>

## AddNamedConnection

Source/Programs/Shared/EpicGames.UBA/IServer.cs, строка 31 · method

```
AddNamedConnection(string name)
```

Явное объявление · строки 31–31

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

