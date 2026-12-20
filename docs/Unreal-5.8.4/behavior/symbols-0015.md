# Записи 14001–15000

[По модулям](README.md) · [Предыдущий том](symbols-0014.md) · [Следующий том](symbols-0016.md)

<a id="sym-14001"></a>

## Free

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 369 · method

```
Free(int offset, int length)
```

AST · строки 369–396

```
371 Если offset < 0
373   Выбрасывает исключение — throw new ArgumentException("Offset is out of range", nameof(offset));
375 Если length < 0 || offset + length > _wrapSize
377   Выбрасывает исключение — throw new ArgumentException("Length is out of range", nameof(length));
380 Если length > 0
382   Под блокировкой — lock (_lockObject)
384     Объявляет — int end = offset + length;
385     Если offset < _head
387       Записывает в _size значение _head - end
390     Иначе
391       Записывает в _size значение (_wrapSize - end) + _head
394   Вызывает _freeEvent.Set()
```

<a id="sym-14002"></a>

## LatestCdcOutput

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 411 · method

```
LatestCdcOutput(ParallelBuzHashChunker pipeline, object? userData, Task<Block> blockTask)
```

Границы Ctags · строки 411–416

```
413 Записывает в _pipeline значение pipeline
414 Записывает в _userData значение userData
415 Записывает в _blockTask значение blockTask
```

<a id="sym-14003"></a>

## MoveNextAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 427 · method

```
MoveNextAsync(CancellationToken cancellationToken = default)
```

AST · строки 427–511

```
429 Объявляет — RingBuffer ringBuffer = _pipeline._ringBuffer;
430 Объявляет — LeafChunkedDataNodeOptions options = _pipeline._options;
434 Объявляет — bool firstChunk = _firstChunk;
435 Записывает в _firstChunk значение false
437 Цикл — for (; ; )
439   Объявляет — Block block = await _blockTask.WaitAsync(cancellationToken);
440   Объявляет — ReadOnlyMemory<byte> blockData = ringBuffer.GetData(block.BufferOffset, block.Length);
443   Обновляет _blockOffset операцией += с _data.Length
444   Записывает в _data значение ReadOnlyMemory<byte>.Empty
447   Цикл — for (; _boundaryIdx < block.Boundaries.Count; _boundaryIdx++)
449     Записывает в (int boundaryOffset, _rollingHash) значение block.Boundaries[_boundaryIdx]
450     Если boundaryOffset >= _blockOffset + options.MaxSize
452       Записывает в _data значение blockData.Slice(_blockOffset, options.MaxSize)
453       Возвращает true
455     Если boundaryOffset >= _blockOffset + options.MinSize
457       Записывает в _data значение blockData.Slice(_blockOffset, boundaryOffset - _blockOffset)
458       Возвращает true
463   Если block.Next == null
465     Записывает в _data значение blockData.Slice(_blockOffset)
466     Записывает в _ значение BuzHash.FindChunkLength(_data.Span, options.MinSize, options.MaxSize, options.TargetSize, out _rollingHash)
468     Если _data.Length == 0 && !firstChunk
470       Вызывает ringBuffer.Free(block.BufferOffset, block.Length)
471       Записывает в _blockTask значение null!
472       Возвращает false
475     Возвращает true
479   Если _blockOffset < block.Length
481     Объявляет — Block nextBlock = await block.Next.WaitAsync(cancellationToken);
485     Объявляет — int appendLength = Math.Min((_blockOffset + options.MaxSize) - block.Length, nextBlock.Length);
486     Если appendLength > 0
488       Объявляет — int blockEnd = block.BufferOffset + block.Length;
489       Если nextBlock.BufferOffset != blockEnd
491         Объявляет — ReadOnlyMemory<byte> copyData = ringBuffer.GetData(nextBlock.BufferOffset, appendLength);
492         Вызывает copyData.CopyTo(ringBuffer.GetData(blockEnd, appendLength))
494       Записывает в blockData значение ringBuffer.GetData(block.BufferOffset, block.Length + appendLength)
497     Объявляет — int chunkLength = BuzHash.FindChunkLength(blockData.Slice(_blockOffset).Span, options.MinSize, options.MaxSize, options.TargetSize, out _rollingHash);
498     Записывает в _data значение blockData.Slice(_blockOffset, chunkLength)
500     Возвращает true
504   Вызывает ringBuffer.Free(block.BufferOffset, block.Length)
507   Записывает в _boundaryIdx значение 0
508   Обновляет _blockOffset операцией -= с block.Length
509   Записывает в _blockTask значение block.Next
```

<a id="sym-14004"></a>

## ParallelBuzHashChunker

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 534 · method

```
ParallelBuzHashChunker(AsyncPipeline pipeline, LeafChunkedDataNodeOptions options)
```

Границы Ctags · строки 534–536

```
536 Пустое тело функции.
```

<a id="sym-14005"></a>

## ParallelBuzHashChunker

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 541 · method

```
ParallelBuzHashChunker(AsyncPipeline pipeline, Memory<byte> buffer, LeafChunkedDataNodeOptions options)
```

Границы Ctags · строки 541–564

```
543 Если buffer.Length < options.MaxSize * 3
545   Выбрасывает исключение — throw new ArgumentException($"Buffer must be large enough to contain three blocks of maximum size", nameof(buffer));
547 Если options.MaxSize > ReadBlockSize
549   Выбрасывает исключение — throw new ArgumentException($"Max chunk size must be less than {ReadBlockSize} bytes", nameof(options));
552 Записывает в _ringBuffer значение new RingBuffer(buffer, buffer.Length - options.MaxSize)
553 Записывает в _options значение options
555 Записывает в _inputChannel значение Channel.CreateUnbounded<ChunkerSource>()
556 Записывает в _outputChannel значение Channel.CreateUnbounded<ChunkerOutput>()
558 Записывает в _inputRequestChannel значение Channel.CreateUnbounded<InputRequest>()
559 Записывает в _blockRequestChannel значение Channel.CreateUnbounded<BlockRequest>()
561 Записывает в _ значение pipeline.AddTask(ProcessInputAsync)
562 Записывает в _ значение pipeline.AddTask(ProcessInputRequestsAsync)
563 Записывает в _ значение pipeline.AddTasks(32, ProcessBlockRequestsAsync)
```

<a id="sym-14006"></a>

## ProcessInputAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 566 · method

```
ProcessInputAsync(CancellationToken cancellationToken)
```

AST · строки 566–583

```
568 Объявляет — ChannelReader<ChunkerSource> inputReader = _inputChannel.Reader;
569 Объявляет — ChannelWriter<ChunkerOutput> outputWriter = _outputChannel.Writer;
571 Цикл с условием — while (await inputReader.WaitToReadAsync(cancellationToken))
573   Объявляет — ChunkerSource? input;
574   Цикл с условием — while (inputReader.TryRead(out input))
576     Объявляет — ChunkerOutput output = await AddAsync(input, cancellationToken);
577     Операция — await outputWriter.WriteAsync(output, cancellationToken)
581 Вызывает _inputRequestChannel.Writer.Complete()
582 Вызывает outputWriter.Complete()
```

<a id="sym-14007"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 585 · method

```
AddAsync(ChunkerSource input, CancellationToken cancellationToken = default)
```

AST · строки 585–590

```
587 Объявляет — InputRequest inputRequest = new(input, new TaskCompletionSource<Block>(TaskCreationOptions.RunContinuationsAsynchronously));
588 Операция — await _inputRequestChannel.Writer.WriteAsync(inputRequest, cancellationToken)
589 Возвращает new LatestCdcOutput(this, input.UserData, inputRequest.FirstBlockTcs.Task)
```

<a id="sym-14008"></a>

## ProcessInputRequestsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 592 · method

```
ProcessInputRequestsAsync(CancellationToken cancellationToken)
```

AST · строки 592–633

```
594 Объявляет — ChannelReader<InputRequest> reader = _inputRequestChannel.Reader;
595 Объявляет — ChannelWriter<BlockRequest> writer = _blockRequestChannel.Writer;
596 Цикл с условием — while (await reader.WaitToReadAsync(cancellationToken))
598   Цикл с условием — while (reader.TryRead(out InputRequest? inputRequest))
600     Объявляет — ChunkerSource input = inputRequest.Input;
602     Объявляет — TaskCompletionSource<Block>? blockTcs = inputRequest.FirstBlockTcs;
603     Цикл — for (long sourceOffset = 0; blockTcs != null;)
606       Объявляет — int readLength = (int)Math.Min(input.Length - sourceOffset, ReadBlockSize);
608       Объявляет — int bufferOffset = await _ringBuffer.AllocAsync(readLength, cancellationToken);
609       Объявляет — Memory<byte> data = _ringBuffer.GetData(bufferOffset, readLength);
610       Объявляет — Task readTask = await input.StartReadAsync(data, cancellationToken);
612       Обновляет sourceOffset операцией += с readLength
615       Объявляет — TaskCompletionSource<Block>? nextBlockTcs;
616       Если sourceOffset >= input.Length
618         Записывает в nextBlockTcs значение null
621       Иначе
622         Записывает в nextBlockTcs значение new TaskCompletionSource<Block>(TaskCreationOptions.RunContinuationsAsynchronously)
625       Объявляет — BlockRequest blockRequest = new(bufferOffset, readLength, readTask, blockTcs, nextBlockTcs?.Task);
626       Операция — await writer.WriteAsync(blockRequest, cancellationToken)
628       Записывает в blockTcs значение nextBlockTcs
632 Вызывает writer.Complete()
```

<a id="sym-14009"></a>

## ProcessBlockRequestsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 635 · method

```
ProcessBlockRequestsAsync(CancellationToken cancellationToken)
```

AST · строки 635–654

```
637 Объявляет — ChannelReader<BlockRequest> reader = _blockRequestChannel.Reader;
638 Цикл с условием — while (await reader.WaitToReadAsync(cancellationToken))
640   Цикл с условием — while (reader.TryRead(out BlockRequest? blockRequest))
643     Операция — await blockRequest.ReadTask
646     Объявляет — Memory<byte> data = _ringBuffer.GetData(blockRequest.BufferOffset, blockRequest.Length);
647     Объявляет — List<(int, uint)> boundaries = BuzHash.FindCandidateSplitPoints(data.Span, _options.WindowSize, _options.Threshold);
650     Объявляет — Block block = new(blockRequest.BufferOffset, blockRequest.Length, boundaries, blockRequest.NextBlock);
651     Вызывает blockRequest.BlockTcs.SetResult(block)
```

<a id="sym-14010"></a>

## BlobKey

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 18 · method

```
BlobKey(IoHash Hash, BlobType Type)
```

Явное объявление · строки 18–18

```
18 Первичный конструктор типа BlobKey. При создании экземпляра передаются параметры (IoHash Hash, BlobType Type). Вид объявления — record_declaration.
```

<a id="sym-14011"></a>

## DedupeCache

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 26 · method

```
DedupeCache(int maxKeys)
```

Границы Ctags · строки 26–31

```
28 Записывает в _maxKeys значение maxKeys
29 Записывает в _blobKeys значение new Queue<BlobKey>(maxKeys)
30 Записывает в _blobKeyToHandle значение new Dictionary<BlobKey, IHashedBlobRef>(maxKeys)
```

<a id="sym-14012"></a>

## Add

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 33 · method

```
Add(BlobKey key, IHashedBlobRef handle)
```

AST · строки 33–41

```
35 Объявляет — BlobKey? prevKey;
36 Если _blobKeys.Count == _maxKeys && _blobKeys.TryDequeue(out prevKey)
38   Вызывает _blobKeyToHandle.Remove(prevKey)
40 Вызывает _blobKeyToHandle.TryAdd(key, handle)
```

<a id="sym-14013"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 43 · method

```
TryGetValue(BlobKey key, [NotNullWhen(true)] out IHashedBlobRef? handle)
```

AST · строки 43–43

```
43 Результат выражения — _blobKeyToHandle.TryGetValue(key, out handle)
```

<a id="sym-14014"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 68 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 68–69

```
69 Результат выражения — _inner!.ReadBlobDataAsync(cancellationToken)
```

<a id="sym-14015"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 75 · method

```
GetHashCode()
```

AST · строки 75–75

```
75 Результат выражения — HashCode.Combine((_inner is null) ? 0 : _inner.GetHashCode(), 1)
```

<a id="sym-14016"></a>

## DedupeBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 97 · method

```
DedupeBlobWriter(IBlobWriter inner, int maxKeys = DefaultMaxKeys)
```

Границы Ctags · строки 97–102

```
100 Записывает в _inner значение (BlobWriter)inner
101 Записывает в _cache значение new DedupeCache(maxKeys)
```

<a id="sym-14017"></a>

## DedupeBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 104 · method

```
DedupeBlobWriter(IBlobWriter inner, DedupeCache cache)
```

Границы Ctags · строки 104–109

```
107 Записывает в _inner значение (BlobWriter)inner
108 Записывает в _cache значение cache
```

<a id="sym-14018"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 112 · method

```
DisposeAsync()
```

AST · строки 112–112

```
112 Результат выражения — _inner.DisposeAsync()
```

<a id="sym-14019"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 115 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 115–115

```
115 Результат выражения — _inner.FlushAsync(cancellationToken)
```

<a id="sym-14020"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 118 · method

```
Fork()
```

AST · строки 118–118

```
118 Результат выражения — new DedupeBlobWriter(_inner.Fork(), _cache)
```

<a id="sym-14021"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 121 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 121–121

```
121 Результат выражения — _inner.GetOutputBuffer(usedSize, desiredSize)
```

<a id="sym-14022"></a>

## AddToCache

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 128 · method

```
AddToCache(BlobType type, IHashedBlobRef blobRef)
```

AST · строки 128–132

```
130 Вызывает _cache.Add(new BlobKey(blobRef.Hash, type), blobRef)
131 Вызывает Interlocked.Increment(ref _numCacheAdds)
```

<a id="sym-14023"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 135 · method

```
WriteBlobAsync(BlobType type, int size, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases, CancellationToken cancellationToken = default)
```

AST · строки 135–163

```
137 Объявляет — ReadOnlyMemory<byte> data = _inner.GetOutputBuffer(size, size).Slice(0, size);
138 Объявляет — IoHash hash = IoHash.Compute(data.Span);
139 Объявляет — BlobKey key = new(hash, type);
141 Объявляет — WrappedHandle? wrappedHandle;
142 Под блокировкой — lock (_cache)
144   Объявляет — IHashedBlobRef? handle;
145   Если _cache.TryGetValue(key, out handle)
147     Операция — _numHits++
148     Обновляет _totalHitsSize операцией += с size
149     Возвращает handle
152   Иначе
153     Операция — _numMisses++
154     Обновляет _totalMissesSize операцией += с size
156     Записывает в wrappedHandle значение new WrappedHandle()
157     Вызывает _cache.Add(key, wrappedHandle)
161 Записывает в wrappedHandle._inner значение await _inner.WriteBlobAsync(type, size, imports.ConvertAll(x => x.Innermost), aliases, cancellationToken)
162 Возвращает wrappedHandle
```

<a id="sym-14024"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 168 · method

```
GetStats()
```

AST · строки 168–177

```
170 Объявляет — StorageStats stats = new();
171 Вызывает stats.Add("Cache hits", _numHits)
172 Вызывает stats.Add("Cache hits size", _totalHitsSize)
173 Вызывает stats.Add("Cache misses", _numMisses)
174 Вызывает stats.Add("Cache misses size", _totalMissesSize)
175 Вызывает stats.Add("Cache adds", _numCacheAdds)
176 Возвращает stats
```

<a id="sym-14025"></a>

## WithDedupe

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 188 · method

```
WithDedupe(this IBlobWriter writer, int maxKeys = DedupeBlobWriter.DefaultMaxKeys)
```

AST · строки 188–188

```
188 Результат выражения — new(writer, maxKeys)
```

<a id="sym-14026"></a>

## CreateDedupeBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 195 · method

```
CreateDedupeBlobWriter(this IStorageNamespace store, int maxKeys = DedupeBlobWriter.DefaultMaxKeys)
```

AST · строки 195–199

```
197 Объявляет — IBlobWriter writer = store.CreateBlobWriter();
198 Возвращает new DedupeBlobWriter(writer, maxKeys)
```

<a id="sym-14027"></a>

## CreateDedupeBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 207 · method

```
CreateDedupeBlobWriter(this IStorageNamespace store, RefName refName, int maxKeys = DedupeBlobWriter.DefaultMaxKeys)
```

AST · строки 207–211

```
209 Объявляет — IBlobWriter writer = store.CreateBlobWriter(refName.ToString());
210 Возвращает new DedupeBlobWriter(writer, maxKeys)
```

<a id="sym-14028"></a>

## AddToCacheAsync

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 219 · method

```
AddToCacheAsync(this DedupeBlobWriter dedupeWriter, IBlobRef<DirectoryNode> directoryNodeRef, CancellationToken cancellationToken = default)
```

AST · строки 219–237

```
221 Объявляет — DirectoryNode directoryNode;
222 Область использования — using (BlobData blobData = await directoryNodeRef.ReadBlobDataAsync(cancellationToken))
224   Объявляет — IHashedBlobRef hashedBlobRef = HashedBlobRef.Create(IoHash.Compute(blobData.Data.Span), directoryNodeRef);
225   Вызывает dedupeWriter.AddToCache(blobData.Type, hashedBlobRef)
226   Записывает в directoryNode значение BlobSerializer.Deserialize<DirectoryNode>(blobData)
229 Перебор — foreach (DirectoryEntry directoryEntry in directoryNode.Directories)
231   Операция — await AddToCacheAsync(dedupeWriter, directoryEntry.Handle, cancellationToken)
233 Перебор — foreach (FileEntry fileEntry in directoryNode.Files)
235   Операция — await AddToCacheAsync(dedupeWriter, fileEntry.Target, cancellationToken)
```

<a id="sym-14029"></a>

## AddToCacheAsync

Source/Programs/Shared/EpicGames.Horde/Storage/DedupeBlobWriter.cs, строка 245 · method

```
AddToCacheAsync(this DedupeBlobWriter dedupeWriter, ChunkedDataNodeRef dataNodeRef, CancellationToken cancellationToken = default)
```

AST · строки 245–263

```
247 Если dataNodeRef.Type == ChunkedDataNodeType.Leaf
249   Объявляет — BlobType blobType = LeafChunkedDataNodeConverter.BlobType;
250   Вызывает dedupeWriter.AddToCache(blobType, dataNodeRef)
252 Иначе
252   Если dataNodeRef.Type == ChunkedDataNodeType.Interior
254     Объявляет — using BlobData blobData = await dataNodeRef.ReadBlobDataAsync(cancellationToken);
255     Вызывает dedupeWriter.AddToCache(blobData.Type, dataNodeRef)
257     Объявляет — InteriorChunkedDataNode interiorNode = BlobSerializer.Deserialize<InteriorChunkedDataNode>(blobData);
258     Перебор — foreach (ChunkedDataNodeRef childNodeRef in interiorNode.Children)
260       Операция — await AddToCacheAsync(dedupeWriter, childNodeRef, cancellationToken)
```

<a id="sym-14030"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/EncodedBlobData.cs, строка 32 · method

```
GetEnumerator()
```

AST · строки 32–32

```
32 Результат выражения — Array.Select(x => new BlobLocator(new Utf8String(x))).GetEnumerator()
```

<a id="sym-14031"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/EncodedBlobData.cs, строка 34 · method

```
IEnumerable.GetEnumerator()
```

AST C# · строки 34–34

```
34 Результат выражения — GetEnumerator()
```

<a id="sym-14032"></a>

## EncodedBlobData

Source/Programs/Shared/EpicGames.Horde/Storage/EncodedBlobData.cs, строка 57 · method

```
EncodedBlobData(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 57–83

```
59 Объявляет — ReadOnlySpan<byte> span = memory.Span;
61 Если span[0] != 'U' || span[1] != 'B' || span[2] != 'D'
63   Выбрасывает исключение — throw new InvalidDataException("Invalid signature data at start of blob");
66 Объявляет — Version version = (Version)span[3];
67 Объявляет — int offset = 4;
69 Если version == Version.Initial
71   Записывает в Type значение BlobType.Read(span.Slice(offset))
72   Обновляет offset операцией += с BlobType.NumBytes
74   Записывает в _imports значение new LocatorCollection(new JaggedReadOnlyMemoryArray(memory.Slice(offset)))
75   Обновляет offset операцией += с _imports.Array.Data.Length
77   Записывает в Payload значение memory.Slice(offset)
80 Иначе
81   Выбрасывает исключение — throw new InvalidDataException($"Unsupported blob data version ({(int)version}");
```

<a id="sym-14033"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Storage/EncodedBlobData.cs, строка 88 · method

```
Create(BlobData blobData)
```

AST · строки 88–97

```
90 Объявляет — BlobLocator[] locators = new BlobLocator[blobData.Imports.Count];
91 Цикл — for (int idx = 0; idx < blobData.Imports.Count; idx++)
93   Записывает в locators[idx] значение blobData.Imports[idx].GetLocator()
96 Возвращает Create(blobData.Type, locators, blobData.Data)
```

<a id="sym-14034"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Storage/EncodedBlobData.cs, строка 102 · method

```
Create(BlobType type, BlobLocator[] locators, ReadOnlyMemory<byte> data)
```

AST · строки 102–111

```
104 Объявляет — int headerLength = GetHeaderLength(locators);
106 Объявляет — byte[] output = new byte[headerLength + data.Length];
107 Вызывает WriteHeader(type, locators, output)
108 Вызывает data.CopyTo(output.AsMemory(headerLength))
110 Возвращает output
```

<a id="sym-14035"></a>

## GetHeaderLength

Source/Programs/Shared/EpicGames.Horde/Storage/EncodedBlobData.cs, строка 116 · method

```
GetHeaderLength(BlobLocator[] locators)
```

AST · строки 116–124

```
118 Объявляет — int length = sizeof(int) + BlobType.NumBytes + (sizeof(int) * (locators.Length + 1));
119 Перебор — foreach (BlobLocator locator in locators)
121   Обновляет length операцией += с locator.Path.Length
123 Возвращает length
```

<a id="sym-14036"></a>

## WriteHeader

Source/Programs/Shared/EpicGames.Horde/Storage/EncodedBlobData.cs, строка 129 · method

```
WriteHeader(BlobType type, BlobLocator[] locators, Span<byte> output)
```

AST · строки 129–159

```
131 Записывает в output[0] значение (byte)'U'
132 Записывает в output[1] значение (byte)'B'
133 Записывает в output[2] значение (byte)'D'
134 Записывает в output[3] значение (byte)s_currentVersion
135 Записывает в output значение output.Slice(4)
137 Вызывает type.Write(output)
138 Записывает в output значение output.Slice(BlobType.NumBytes)
141 Объявляет — int offset = sizeof(int) * (locators.Length + 1);
142 Перебор — foreach (BlobLocator locator in locators)
144   Вызывает BinaryPrimitives.WriteInt32LittleEndian(output, offset)
145   Записывает в output значение output.Slice(sizeof(int))
146   Обновляет offset операцией += с locator.Path.Length
150 Вызывает BinaryPrimitives.WriteInt32LittleEndian(output, offset)
151 Записывает в output значение output.Slice(sizeof(int))
154 Перебор — foreach (BlobLocator locator in locators)
156   Вызывает locator.Path.Span.CopyTo(output)
157   Записывает в output значение output.Slice(locator.Path.Length)
```

<a id="sym-14037"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 28 · method

```
Parse(object value)
```

AST · строки 28–31

```
30 Возвращает IoHash.Parse((string)value)
```

<a id="sym-14038"></a>

## SetValue

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 33 · method

```
SetValue(IDbDataParameter parameter, IoHash value)
```

AST · строки 33–37

```
35 Записывает в parameter.DbType значение DbType.AnsiStringFixedLength
36 Записывает в parameter.Value значение value.ToString()
```

<a id="sym-14039"></a>

## FileMetadataDb

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 44 · method

```
FileMetadataDb(SqliteConnection connection)
```

Границы Ctags · строки 44–47

```
46 Записывает в _connection значение connection
```

<a id="sym-14040"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 50 · method

```
Dispose()
```

AST · строки 50–53

```
52 Вызывает _connection.Dispose()
```

<a id="sym-14041"></a>

## CreateInMemoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 58 · method

```
CreateInMemoryAsync(CancellationToken cancellationToken = default)
```

AST · строки 58–61

```
60 Возвращает await CreateAsync("Data Source=:memory:", cancellationToken)
```

<a id="sym-14042"></a>

## CreateFromFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 66 · method

```
CreateFromFileAsync(FileReference file, CancellationToken cancellationToken = default)
```

AST · строки 66–69

```
68 Возвращает await CreateAsync($"Data Source={file}", cancellationToken)
```

<a id="sym-14043"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 71 · method

```
CreateAsync(string connectionString, CancellationToken cancellationToken)
```

AST · строки 71–139

```
73 Вызывает SqlMapper.AddTypeHandler<IoHash>(s_hashTypeMapper)
75 Объявляет — SqliteConnection? connection = new(connectionString);
76 Защищённый блок — try
78   Операция — await connection.OpenAsync(cancellationToken)
80   Объявляет — int version = await connection.ExecuteScalarAsync<int>("PRAGMA user_version;");
81   Если version == 0
84     Операция — await connection.ExecuteAsync( "CREATE TABLE Directories (" + " id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT," + " parentDirectoryId INTEGER," + " name TEXT NOT NULL," + " FOREIGN KEY (parentDirectoryId) REFERENCES Directories(id));", cancellationToken)
91     Операция — await connection.ExecuteAsync( "CREATE INDEX DirectoryParents ON Directories(parentDirectoryId);", cancellationToken)
94     Операция — await connection.ExecuteAsync( "INSERT INTO Directories VALUES (0, NULL, \"\");", cancellationToken)
98     Операция — await connection.ExecuteAsync( "CREATE TABLE Files (" + " id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT," + " directoryId INTEGER NOT NULL," + " name TEXT NOT NULL," + " time INTEGER NOT NULL," + " length INTEGER NOT NULL," + " FOREIGN KEY(directoryId) REFERENCES Directories(id));", cancellationToken)
107     Операция — await connection.ExecuteAsync( "CREATE INDEX FileParents ON Files(directoryId);", cancellationToken)
111     Операция — await connection.ExecuteAsync( "CREATE TABLE Chunks (" + " id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT," + " fileId INTEGER NOT NULL," + " offset INTEGER NOT NULL," + " length INTEGER NOT NULL," + " hash VARCHAR NOT NULL," + " FOREIGN KEY(fileId) REFERENCES Files(id));", cancellationToken)
120     Операция — await connection.ExecuteAsync( "CREATE INDEX ChunkParents ON Chunks(fileId);", cancellationToken)
123     Операция — await connection.ExecuteAsync( "CREATE INDEX ChunkHashes ON Chunks(hash);", cancellationToken)
127     Операция — await connection.ExecuteAsync( "PRAGMA user_version = 1;", cancellationToken)
130     Записывает в version значение 1
132   Возвращает new FileMetadataDb(connection)
134   Обработчик исключения — catch
136     Операция — await connection.DisposeAsync()
137     Выбрасывает исключение — throw;
```

<a id="sym-14044"></a>

## AddFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 146 · method

```
AddFileAsync(int directoryId, string name, DateTime time, long length)
```

AST · строки 146–150

```
148 Объявляет — FileRow row = new(directoryId, name, time, length);
149 Возвращает await _connection.ExecuteScalarAsync<int>("INSERT INTO Files (DirectoryId, Name, Time, Length) VALUES (@DirectoryId, @Name, @Time, @Length); SELECT last_insert_rowid();", row)
```

<a id="sym-14045"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 155 · method

```
AddFilesAsync(IEnumerable<FileRow> files)
```

AST · строки 155–158

```
157 Операция — await _connection.ExecuteAsync("INSERT INTO Files (DirectoryId, Name, Time, Length) VALUES (@DirectoryId, @Name, @Time, @Length);", files)
```

<a id="sym-14046"></a>

## GetFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 163 · method

```
GetFileAsync(int fileId)
```

AST · строки 163–166

```
165 Возвращает _connection.QuerySingleAsync<FileRow>("SELECT * FROM Files WHERE Id = @FileId", new { FileId = fileId })
```

<a id="sym-14047"></a>

## FindFilesInDirectoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 171 · method

```
FindFilesInDirectoryAsync(int directoryId)
```

AST · строки 171–174

```
173 Возвращает _connection.QueryAsync<FileRow>("SELECT * FROM Files WHERE DirectoryId = @DirectoryId", new { DirectoryId = directoryId })
```

<a id="sym-14048"></a>

## FindFilesInDirectoriesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 179 · method

```
FindFilesInDirectoriesAsync(IEnumerable<int> directoryIds)
```

AST · строки 179–182

```
181 Возвращает _connection.QueryAsync<FileRow>("SELECT * FROM Files WHERE DirectoryId IN (@DirectoryIds)", new { DirectoryIds = directoryIds })
```

<a id="sym-14049"></a>

## GetFilePathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 187 · method

```
GetFilePathAsync(int id)
```

AST · строки 187–192

```
189 Объявляет — StringBuilder builder = new();
190 Операция — await GetFilePathAsync(id, builder)
191 Возвращает builder.ToString()
```

<a id="sym-14050"></a>

## GetFilePathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 197 · method

```
GetFilePathAsync(int id, StringBuilder builder)
```

AST · строки 197–202

```
199 Объявляет — FileRow file = await GetFileAsync(id);
200 Операция — await GetDirectoryPathAsync(file.DirectoryId, builder)
201 Вызывает builder.Append(file.Name)
```

<a id="sym-14051"></a>

## RemoveFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 207 · method

```
RemoveFileAsync(int fileId)
```

AST · строки 207–210

```
209 Операция — await _connection.ExecuteAsync("DELETE FROM Chunks WHERE FileId = @FileId; DELETE FROM Files WHERE FileId = @FileId;", fileId)
```

<a id="sym-14052"></a>

## AddChunkAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 219 · method

```
AddChunkAsync(int fileId, long offset, long length, IoHash hash)
```

AST · строки 219–223

```
221 Объявляет — ChunkRow row = new(fileId, offset, length, hash);
222 Возвращает await _connection.ExecuteScalarAsync<int>("INSERT INTO Chunks (FileId, Offset, Length, Hash) VALUES (@FileId, @Offset, @Length, @Hash); SELECT last_insert_rowid();", row)
```

<a id="sym-14053"></a>

## AddChunksAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 228 · method

```
AddChunksAsync(IEnumerable<ChunkRow> chunks)
```

AST · строки 228–231

```
230 Операция — await _connection.ExecuteScalarAsync<int>("INSERT INTO Chunks (FileId, Offset, Length, Hash) VALUES (@FileId, @Offset, @Length, @Hash);", chunks)
```

<a id="sym-14054"></a>

## GetChunkAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 236 · method

```
GetChunkAsync(int chunkId)
```

AST · строки 236–239

```
238 Возвращает await _connection.QuerySingleAsync<ChunkRow>("SELECT * FROM Chunks WHERE id = @ChunkId;", new { ChunkId = chunkId })
```

<a id="sym-14055"></a>

## FindChunksAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 244 · method

```
FindChunksAsync(IoHash hash, long length)
```

AST · строки 244–247

```
246 Возвращает await _connection.QueryAsync<ChunkRow>("SELECT * FROM Chunks WHERE hash = @Hash AND length = @Length;", new { Hash = hash, Length = length })
```

<a id="sym-14056"></a>

## FindChunksForFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 252 · method

```
FindChunksForFileAsync(int fileId)
```

AST · строки 252–255

```
254 Возвращает await _connection.QueryAsync<ChunkRow>("SELECT * FROM Chunks WHERE fileId = @FileId;", new { FileId = fileId })
```

<a id="sym-14057"></a>

## RemoveChunksForFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 260 · method

```
RemoveChunksForFileAsync(int fileId)
```

AST · строки 260–263

```
262 Операция — await _connection.ExecuteAsync("DELETE FROM Chunks WHERE FileId = @FileId; DELETE FROM Files WHERE FileId = @FileId;", fileId)
```

<a id="sym-14058"></a>

## RemoveChunksForFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 268 · method

```
RemoveChunksForFilesAsync(IEnumerable<int> fileIds)
```

AST · строки 268–271

```
270 Операция — await _connection.ExecuteAsync("DELETE FROM Chunks WHERE FileId IN (@FileIds);", new { FileIds = fileIds })
```

<a id="sym-14059"></a>

## AddDirectoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 280 · method

```
AddDirectoryAsync(int parentDirectoryId, string name)
```

AST · строки 280–284

```
282 Объявляет — DirectoryRow row = new() { ParentDirectoryId = parentDirectoryId, Name = name };
283 Возвращает await _connection.ExecuteScalarAsync<int>("INSERT INTO Directories (ParentDirectoryId, Name) VALUES (@ParentDirectoryId, @Name); SELECT last_insert_rowid();", row)
```

<a id="sym-14060"></a>

## AddDirectoriesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 289 · method

```
AddDirectoriesAsync(IEnumerable<DirectoryRow> dirs)
```

AST · строки 289–292

```
291 Операция — await _connection.ExecuteAsync("INSERT INTO Directories (ParentDirectoryId, Name) VALUES (@ParentDirectoryId, @Name);", dirs)
```

<a id="sym-14061"></a>

## GetDirectoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 297 · method

```
GetDirectoryAsync(int id)
```

AST · строки 297–300

```
299 Возвращает await _connection.QuerySingleAsync<DirectoryRow>("SELECT * FROM Directories WHERE Id = @Id;", new { Id = id })
```

<a id="sym-14062"></a>

## GetDirectoryPathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 305 · method

```
GetDirectoryPathAsync(int id)
```

AST · строки 305–310

```
307 Объявляет — StringBuilder builder = new();
308 Операция — await GetDirectoryPathAsync(id, builder)
309 Возвращает builder.ToString()
```

<a id="sym-14063"></a>

## GetDirectoryPathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 315 · method

```
GetDirectoryPathAsync(int id, StringBuilder builder)
```

AST · строки 315–324

```
317 Если id != RootDirectoryId
319   Объявляет — DirectoryRow row = await GetDirectoryAsync(id);
320   Операция — await GetDirectoryPathAsync(row.ParentDirectoryId, builder)
321   Вызывает builder.Append(row.Name)
322   Вызывает builder.Append('/')
```

<a id="sym-14064"></a>

## GetDirectoriesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 329 · method

```
GetDirectoriesAsync(int parentDirectoryId)
```

AST · строки 329–332

```
331 Возвращает await _connection.QueryAsync<DirectoryRow>("SELECT * FROM Directories WHERE ParentDirectoryId = @ParentDirectoryId;", new { ParentDirectoryId = parentDirectoryId })
```

<a id="sym-14065"></a>

## RemoveDirectoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 337 · method

```
RemoveDirectoryAsync(int directoryId)
```

AST · строки 337–341

```
339 Операция — await RemoveDirectoryContentsAsync(directoryId)
340 Операция — await _connection.ExecuteAsync("DELETE FROM Directories WHERE Id = @Id;", new { Id = directoryId })
```

<a id="sym-14066"></a>

## RemoveDirectoriesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 346 · method

```
RemoveDirectoriesAsync(IEnumerable<int> directoryIds)
```

AST · строки 346–350

```
348 Операция — await RemoveDirectoryContentsAsync(directoryIds)
349 Операция — await _connection.ExecuteAsync("DELETE FROM Directories WHERE Id IN (@DirectoryIds);", new { DirectoryIds = directoryIds })
```

<a id="sym-14067"></a>

## RemoveDirectoryContentsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 355 · method

```
RemoveDirectoryContentsAsync(int directoryId)
```

AST · строки 355–358

```
357 Операция — await RemoveDirectoryContentsAsync([directoryId])
```

<a id="sym-14068"></a>

## RemoveDirectoryContentsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 363 · method

```
RemoveDirectoryContentsAsync(IEnumerable<int> directoryIds)
```

AST · строки 363–380

```
365 Объявляет — object directoryIdList = new { DirectoryIds = directoryIds };
367 Объявляет — IEnumerable<int> subDirectoryIds = await _connection.QueryAsync<int>("SELECT Id FROM Directories WHERE ParentDirectoryId IN (@DirectoryIds);", directoryIdList);
368 Если subDirectoryIds.Any()
370   Операция — await RemoveDirectoryContentsAsync(subDirectoryIds)
371   Операция — await _connection.ExecuteAsync("DELETE FROM Directories WHERE ParentDirectoryId IN (@DirectoryIds);", directoryIdList)
374 Объявляет — IEnumerable<int> fileIds = await _connection.QueryAsync<int>("SELECT (Id) FROM Files WHERE DirectoryId IN (@DirectoryIds);", directoryIdList);
375 Если fileIds.Any()
377   Операция — await RemoveChunksForFilesAsync(fileIds)
378   Операция — await _connection.ExecuteAsync("DELETE FROM Files WHERE DirectoryId IN (@DirectoryIds);", directoryIdList)
```

<a id="sym-14069"></a>

## FileRow

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 393 · method

```
FileRow(int Id, int DirectoryId, string Name, DateTime Time, long Length)
```

AST · строки 393–408

```
399 Инициализирует — : this(-1, -1, String.Empty, DateTime.MinValue, 0)
400 Пустое тело функции.
```

<a id="sym-14070"></a>

## DirectoryRow

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 416 · method

```
DirectoryRow(int Id, int ParentDirectoryId, string Name)
```

AST · строки 416–431

```
422 Инициализирует — : this(-1, -1, String.Empty)
423 Пустое тело функции.
```

<a id="sym-14071"></a>

## ChunkRow

Source/Programs/Shared/EpicGames.Horde/Storage/FileMetadataDb.cs, строка 441 · method

```
ChunkRow(int Id, int FileId, long Offset, long Length, IoHash Hash)
```

AST · строки 441–456

```
447 Инициализирует — : this(-1, -1, 0, 0, IoHash.Zero)
448 Пустое тело функции.
```

<a id="sym-14072"></a>

## GitCommit

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitCommit.cs, строка 57 · method

```
GitCommit(Sha1Hash tree, Utf8String message)
```

Границы Ctags · строки 57–61

```
59 Вызывает AddProperty(GitCommitProperty.Tree, tree.ToUtf8String())
60 Записывает в Message значение message
```

<a id="sym-14073"></a>

## AddProperty

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitCommit.cs, строка 68 · method

```
AddProperty(Utf8String name, Utf8String value)
```

AST · строки 68–71

```
70 Вызывает Properties.Add(new KeyValuePair<Utf8String, Utf8String>(name, value))
```

<a id="sym-14074"></a>

## GetProperty

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitCommit.cs, строка 78 · method

```
GetProperty(Utf8String name)
```

AST · строки 78–88

```
80 Перебор — foreach (KeyValuePair<Utf8String, Utf8String> pair in Properties)
82   Если pair.Key == name
84     Возвращает pair.Value
87 Возвращает Utf8String.Empty
```

<a id="sym-14075"></a>

## FindProperties

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitCommit.cs, строка 95 · method

```
FindProperties(Utf8String name)
```

AST · строки 95–104

```
97 Перебор — foreach (KeyValuePair<Utf8String, Utf8String> pair in Properties)
99   Если pair.Key == name
101     Передаёт управление итератору — yield return pair.Value;
```

<a id="sym-14076"></a>

## GetTree

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitCommit.cs, строка 109 · method

```
GetTree()
```

AST · строки 109–109

```
109 Результат выражения — Sha1Hash.Parse(GetProperty(GitCommitProperty.Tree))
```

<a id="sym-14077"></a>

## GetParents

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitCommit.cs, строка 114 · method

```
GetParents()
```

AST · строки 114–114

```
114 Результат выражения — FindProperties(GitCommitProperty.Parent).Select(x => Sha1Hash.Parse(x))
```

<a id="sym-14078"></a>

## Serialize

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitCommit.cs, строка 120 · method

```
Serialize()
```

AST · строки 120–152

```
122 Объявляет — int size = Message.Length + 1 + Properties.Sum(x => x.Key.Length + x.Value.Length + 2);
124 Объявляет — Span<byte> header = GitObject.WriteHeader(GitObjectType.Commit, size, stackalloc byte[32]);
126 Объявляет — byte[] data = new byte[header.Length + size];
127 Вызывает header.CopyTo(data)
129 Объявляет — Span<byte> output = data.AsSpan(header.Length);
130 Перебор — foreach (KeyValuePair<Utf8String, Utf8String> pair in Properties)
132   Вызывает pair.Key.Span.CopyTo(output)
133   Записывает в output значение output.Slice(pair.Key.Length)
135   Записывает в output[0] значение (byte)' '
136   Записывает в output значение output.Slice(1)
138   Вызывает pair.Value.Span.CopyTo(output)
139   Записывает в output значение output.Slice(pair.Value.Length)
141   Записывает в output[0] значение (byte)'\n'
142   Записывает в output значение output.Slice(1)
145 Записывает в output[0] значение (byte)'\n'
146 Записывает в output значение output.Slice(1)
148 Вызывает Message.Span.CopyTo(output)
149 Вызывает Debug.Assert(output.Length == Message.Length)
151 Возвращает data
```

<a id="sym-14079"></a>

## WriteHeaderAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitObject.cs, строка 46 · method

```
WriteHeaderAsync(Stream stream, Utf8String type, long size, CancellationToken cancellationToken = default)
```

AST · строки 46–51

```
48 Объявляет — byte[] header = new byte[32];
49 Объявляет — int length = WriteHeader(type, size, header).Length;
50 Операция — await stream.WriteAsync(header.AsMemory(0, length), cancellationToken)
```

<a id="sym-14080"></a>

## WriteHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitObject.cs, строка 59 · method

```
WriteHeader(Utf8String type, long size, IncrementalHash hash)
```

AST · строки 59–63

```
61 Объявляет — Span<byte> header = WriteHeader(type, size, stackalloc byte[32]);
62 Вызывает hash.AppendData(header)
```

<a id="sym-14081"></a>

## WriteHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitObject.cs, строка 72 · method

```
WriteHeader(Utf8String type, long size, Span<byte> buffer)
```

AST · строки 72–93

```
74 Вызывает type.Span.CopyTo(buffer)
75 Записывает в buffer[type.Length] значение (byte)' '
77 Объявляет — int start = type.Length + 1;
78 Объявляет — int end = start;
79 Цикл — for (; ; )
81   Записывает в buffer[end++] значение (byte)('0' + (size % 10))
82   Обновляет size операцией /= с 10
83   Если size == 0
85     Выходит из ближайшего цикла или switch — break;
89 Вызывает buffer.Slice(start, end - start).Reverse()
90 Записывает в buffer[end] значение 0
92 Возвращает buffer.Slice(0, end + 1)
```

<a id="sym-14082"></a>

## GetHash

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitTree.cs, строка 45 · method

```
GetHash()
```

AST · строки 45–70

```
47 Объявляет — Span<byte> buffer = stackalloc byte[32];
48 Область использования — using (IncrementalHash hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA1))
50   Объявляет — int size = GetPayloadSize();
51   Вызывает GitObject.WriteHeader(GitObjectType.Tree, size, hash)
53   Перебор — foreach (GitTreeEntry entry in Entries)
55     Вызывает hash.AppendData(entry.Mode.Span)
57     Записывает в buffer[0] значение (byte)' '
58     Вызывает hash.AppendData(buffer.Slice(0, 1))
60     Вызывает hash.AppendData(entry.Name.Span)
62     Записывает в buffer[0] значение 0
63     Вызывает entry.Hash.CopyTo(buffer.Slice(1))
64     Вызывает hash.AppendData(buffer.Slice(0, Sha1Hash.NumBytes + 1))
67   Вызывает hash.GetHashAndReset(buffer)
68   Возвращает new Sha1Hash(buffer)
```

<a id="sym-14083"></a>

## Serialize

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitTree.cs, строка 76 · method

```
Serialize()
```

AST · строки 76–101

```
78 Объявляет — int size = GetPayloadSize();
80 Объявляет — Span<byte> header = GitObject.WriteHeader(GitObjectType.Tree, size, stackalloc byte[32]);
82 Объявляет — byte[] data = new byte[header.Length + size];
83 Вызывает header.CopyTo(data)
85 Объявляет — Span<byte> output = data.AsSpan(header.Length);
86 Перебор — foreach (GitTreeEntry entry in Entries)
88   Вызывает entry.Mode.Span.CopyTo(output)
89   Записывает в output[entry.Mode.Length] значение (byte)' '
90   Записывает в output значение output.Slice(entry.Mode.Length + 1)
92   Вызывает entry.Name.Span.CopyTo(output)
93   Записывает в output[entry.Name.Length] значение 0
94   Записывает в output значение output.Slice(entry.Name.Length + 1)
96   Вызывает entry.Hash.CopyTo(output)
97   Записывает в output значение output.Slice(Sha1Hash.NumBytes)
100 Возвращает data
```

<a id="sym-14084"></a>

## GetPayloadSize

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitTree.cs, строка 103 · method

```
GetPayloadSize()
```

AST · строки 103–111

```
105 Объявляет — int size = 0;
106 Перебор — foreach (GitTreeEntry entry in Entries)
108   Обновляет size операцией += с entry.Mode.Length + 1 + entry.Name.Length + 1 + Sha1Hash.NumBytes
110 Возвращает size
```

<a id="sym-14085"></a>

## GitTreeEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Git/GitTree.cs, строка 137 · method

```
GitTreeEntry(Utf8String mode, Utf8String name, Sha1Hash hash)
```

Границы Ctags · строки 137–142

```
139 Записывает в Mode значение mode
140 Записывает в Name значение name
141 Записывает в Hash значение hash
```

<a id="sym-14086"></a>

## HttpStorageClient

Source/Programs/Shared/EpicGames.Horde/Storage/HttpStorageClient.cs, строка 23 · method

```
HttpStorageClient(HttpStorageBackendFactory backendFactory, BundleCache bundleCache, IOptionsSnapshot<HordeOptions> hordeOptions, ILogger<BundleStorageNamespace> clientLogger)
```

Границы Ctags · строки 23–29

```
25 Записывает в _backendFactory значение backendFactory
26 Записывает в _bundleCache значение bundleCache
27 Записывает в _hordeOptions значение hordeOptions
28 Записывает в _clientLogger значение clientLogger
```

<a id="sym-14087"></a>

## GetNamespaceWithPath

Source/Programs/Shared/EpicGames.Horde/Storage/HttpStorageClient.cs, строка 37 · method

```
GetNamespaceWithPath(string basePath, string? accessToken = null, bool withBackendCache = true)
```

AST · строки 37–41

```
39 Объявляет — IStorageBackend backend = _backendFactory.CreateBackend(basePath, accessToken, withBackendCache);
40 Возвращает new BundleStorageNamespace(backend, _bundleCache, _hordeOptions.Value.Bundle, _clientLogger)
```

<a id="sym-14088"></a>

## GetNamespace

Source/Programs/Shared/EpicGames.Horde/Storage/HttpStorageClient.cs, строка 49 · method

```
GetNamespace(NamespaceId namespaceId, string? accessToken = null, bool withBackendCache = true)
```

AST · строки 49–49

```
49 Результат выражения — GetNamespaceWithPath($"api/v1/storage/{namespaceId}", accessToken, withBackendCache)
```

<a id="sym-14089"></a>

## ReadBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobReader.cs, строка 34 · method

```
ReadBlobRef()
```

Комментарий исходника

```
<summary>
Gets the next serialized blob handle
</summary>
```

<a id="sym-14090"></a>

## ReadBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobReader.cs, строка 39 · method

```
ReadBlobRef()
```

Комментарий исходника

```
<summary>
Gets the next serialized blob handle
</summary>
```

<a id="sym-14091"></a>

## BlobReader

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobReader.cs, строка 84 · method

```
BlobReader(BlobData blobData, BlobSerializerOptions? options)
```

Границы Ctags · строки 84–89

```
87 Записывает в _blobData значение blobData
88 Записывает в _options значение options ?? BlobSerializerOptions.Default
```

<a id="sym-14092"></a>

## ReadBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobReader.cs, строка 94 · method

```
ReadBlobRef()
```

AST · строки 94–99

```
96 Объявляет — IBlobRef import = Imports[_importIdx++];
97 Объявляет — IoHash hash = this.ReadIoHash();
98 Возвращает HashedBlobRef.Create(hash, import)
```

<a id="sym-14093"></a>

## ReadBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobReader.cs, строка 104 · method

```
ReadBlobRef()
```

AST · строки 104–109

```
106 Объявляет — IBlobRef import = Imports[_importIdx++];
107 Объявляет — IoHash hash = this.ReadIoHash();
108 Возвращает HashedBlobRef.Create<T>(hash, import, _options)
```

<a id="sym-14094"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 23 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Flush the referenced data to underlying storage
</summary>
```

<a id="sym-14095"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 29 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Reads the blob's data
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-14096"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 36 · method

```
TryGetLocator([NotNullWhen(true)] out BlobLocator locator)
```

Комментарий исходника

```
<summary>
Attempt to get a path for this blob.
</summary>
<param name="locator">Receives the blob path on success.</param>
<returns>True if a path was available, false if the blob has not yet been flushed to storage.</returns>
```

<a id="sym-14097"></a>

## TypedBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 65 · method

```
TypedBlobRef(IBlobRef inner, BlobSerializerOptions? serializerOptions)
```

Границы Ctags · строки 65–69

```
67 Записывает в _inner значение inner
68 Записывает в SerializerOptions значение serializerOptions
```

<a id="sym-14098"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 71 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 71–72

```
72 Результат выражения — _inner.FlushAsync(cancellationToken)
```

<a id="sym-14099"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 74 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 74–75

```
75 Результат выражения — _inner.ReadBlobDataAsync(cancellationToken)
```

<a id="sym-14100"></a>

## ForType

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 87 · method

```
ForType(this IBlobRef blobRef, BlobSerializerOptions? serializerOptions = null)
```

AST · строки 87–88

```
88 Результат выражения — new TypedBlobRef<T>(blobRef, serializerOptions)
```

<a id="sym-14101"></a>

## GetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobRef.cs, строка 94 · method

```
GetLocator(this IBlobRef import)
```

AST · строки 94–102

```
96 Объявляет — BlobLocator locator;
97 Если !import.TryGetLocator(out locator)
99   Выбрасывает исключение — throw new InvalidOperationException("Blob has not yet been written to storage");
101 Возвращает locator
```

<a id="sym-14102"></a>

## AddAlias

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 35 · method

```
AddAlias(string name, int rank, ReadOnlyMemory<byte> data = default)
```

Комментарий исходника

```
<summary>
Adds an alias to the blob currently being written
</summary>
<param name="name">Name of the alias</param>
<param name="rank">Rank to use when finding blobs by alias</param>
<param name="data">Inline data to store with the alias</param>
```

<a id="sym-14103"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 41 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Flush any pending nodes to storage
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-14104"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 47 · method

```
Fork()
```

Комментарий исходника

```
<summary>
Create another writer instance, allowing multiple threads to write in parallel.
</summary>
<returns>New writer instance</returns>
```

<a id="sym-14105"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 55 · method

```
CompleteAsync(BlobType type, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Finish writing a blob that has been written into the output buffer.
</summary>
<param name="type">Type of the node that was written</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Handle to the written node</returns>
```

<a id="sym-14106"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 63 · method

```
CompleteAsync(BlobType type, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Finish writing a blob that has been written into the output buffer.
</summary>
<param name="type">Type of the node that was written</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Handle to the written node</returns>
```

<a id="sym-14107"></a>

## WriteBlobHandleDangerous

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 70 · method

```
WriteBlobHandleDangerous(IBlobRef handle)
```

Комментарий исходника

```
<summary>
Writes a reference to another blob. NOTE: This does not write anything to the underlying output stream, which prevents the data forming a Merkle tree
unless guaranteed uniqueness via a hash being written separately.
</summary>
<param name="handle">Referenced blob</param>
```

<a id="sym-14108"></a>

## WriteBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 76 · method

```
WriteBlobRef(IHashedBlobRef blobRef)
```

Комментарий исходника

```
<summary>
Writes a reference to another blob. The blob's hash is serialized to the output stream.
</summary>
<param name="blobRef">Referenced blob</param>
```

<a id="sym-14109"></a>

## AliasInfo

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 85 · method

```
AliasInfo(string Name, int Rank, ReadOnlyMemory<byte> Data)
```

Комментарий исходника

```
<summary>
Information about an alias to be added alongside a blob
</summary>
<param name="Name">Name of the alias</param>
<param name="Rank">Rank of the alias</param>
<param name="Data">Inline data to be stored for the alias</param>
```

<a id="sym-14110"></a>

## ComputeHash

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 119 · method

```
ComputeHash()
```

AST · строки 119–119

```
119 Результат выражения — IoHash.Compute(_memory.Span.Slice(0, _length))
```

<a id="sym-14111"></a>

## WriteBlobHandleDangerous

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 122 · method

```
WriteBlobHandleDangerous(IBlobRef target)
```

AST · строки 122–125

```
124 Вызывает _imports.Add(target)
```

<a id="sym-14112"></a>

## WriteBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 130 · method

```
WriteBlobRef(IHashedBlobRef target)
```

AST · строки 130–134

```
132 Вызывает this.WriteIoHash(target.Hash)
133 Вызывает WriteBlobHandleDangerous(target)
```

<a id="sym-14113"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 137 · method

```
GetSpan(int sizeHint = 0)
```

AST · строки 137–137

```
137 Результат выражения — GetMemory(sizeHint).Span
```

<a id="sym-14114"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 140 · method

```
GetMemory(int sizeHint = 0)
```

AST · строки 140–149

```
142 Объявляет — int newLength = _length + Math.Max(sizeHint, 1);
143 Если newLength > _memory.Length
145   Записывает в newLength значение _length + Math.Max(sizeHint, 1024)
146   Записывает в _memory значение GetOutputBuffer(_length, Math.Max(_memory.Length * 2, newLength))
148 Возвращает _memory.Slice(_length)
```

<a id="sym-14115"></a>

## Advance

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 152 · method

```
Advance(int length)
```

AST · строки 152–152

```
152 Результат выражения — _length += length
```

<a id="sym-14116"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 160 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

Явное объявление · строки 160–160

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14117"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 171 · method

```
WriteBlobAsync(BlobType type, int size, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases, CancellationToken cancellationToken)
```

Явное объявление · строки 171–171

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14118"></a>

## AddAlias

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 174 · method

```
AddAlias(string name, int rank, ReadOnlyMemory<byte> data)
```

AST · строки 174–175

```
175 Результат выражения — _aliases.Add(new AliasInfo(name, rank, data))
```

<a id="sym-14119"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 178 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

Явное объявление · строки 178–178

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14120"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 181 · method

```
Fork()
```

Явное объявление · строки 181–181

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14121"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 184 · method

```
CompleteAsync(BlobType type, CancellationToken cancellationToken = default)
```

AST · строки 184–194

```
186 Объявляет — IHashedBlobRef blobRef = await WriteBlobAsync(type, _length, _imports, _aliases, cancellationToken);
188 Записывает в _memory значение default
189 Записывает в _length значение 0
190 Вызывает _imports.Clear()
191 Вызывает _aliases.Clear()
193 Возвращает blobRef
```

<a id="sym-14122"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 197 · method

```
CompleteAsync(BlobType type, CancellationToken cancellationToken = default)
```

AST · строки 197–202

```
199 Объявляет — IoHash hash = IoHash.Compute(_memory.Span.Slice(0, _length));
200 Объявляет — IHashedBlobRef blobRef = await CompleteAsync(type, cancellationToken);
201 Возвращает HashedBlobRef.Create<T>(hash, blobRef, _options)
```

<a id="sym-14123"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 205 · method

```
DisposeAsync()
```

Явное объявление · строки 205–205

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14124"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 223 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 223–224

```
224 Результат выражения — default
```

<a id="sym-14125"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 226 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 226–227

```
227 Результат выражения — throw new NotSupportedException()
```

<a id="sym-14126"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 229 · method

```
TryGetLocator([NotNullWhen(true)] out BlobLocator locator)
```

AST · строки 229–233

```
231 Записывает в locator значение new BlobLocator(Hash.ToUtf8String())
232 Возвращает true
```

<a id="sym-14127"></a>

## NullBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 242 · method

```
NullBlobWriter(BlobSerializerOptions options)
```

Границы Ctags · строки 242–247

```
245 Записывает в _memoryWriter значение new ChunkedMemoryWriter()
246 Записывает в _options значение options
```

<a id="sym-14128"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 250 · method

```
DisposeAsync()
```

AST · строки 250–255

```
252 Вызывает GC.SuppressFinalize(this)
253 Вызывает _memoryWriter.Dispose()
254 Возвращает new ValueTask()
```

<a id="sym-14129"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 258 · method

```
WriteBlobAsync(BlobType type, int size, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases, CancellationToken cancellationToken)
```

AST · строки 258–264

```
260 Объявляет — Memory<byte> memory = _memoryWriter.GetMemoryAndAdvance(size);
261 Объявляет — IoHash hash = IoHash.Compute(memory.Span);
262 Вызывает _memoryWriter.Clear()
263 Возвращает new ValueTask<IHashedBlobRef>(new BlobRef(hash))
```

<a id="sym-14130"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 267 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 267–268

```
268 Результат выражения — _memoryWriter.GetMemory(usedSize, desiredSize)
```

<a id="sym-14131"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 271 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 271–272

```
272 Результат выражения — Task.CompletedTask
```

<a id="sym-14132"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 275 · method

```
Fork()
```

AST · строки 275–276

```
276 Результат выражения — new NullBlobWriter(_options)
```

<a id="sym-14133"></a>

## BlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 290 · method

```
BlobRef(int index, BlobData data)
```

Границы Ctags · строки 290–295

```
292 Записывает в _index значение index
293 Записывает в _hash значение IoHash.Compute(data.Data.Span)
294 Записывает в _data значение data
```

<a id="sym-14134"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 306 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 306–307

```
307 Результат выражения — default
```

<a id="sym-14135"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 309 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 309–310

```
310 Результат выражения — new(_data)
```

<a id="sym-14136"></a>

## MemoryBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 322 · method

```
MemoryBlobWriter(BlobSerializerOptions options)
```

Границы Ctags · строки 322–326

```
325 Записывает в _memoryWriter значение new ChunkedMemoryWriter()
```

<a id="sym-14137"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 329 · method

```
DisposeAsync()
```

AST · строки 329–334

```
331 Вызывает GC.SuppressFinalize(this)
332 Вызывает _memoryWriter.Dispose()
333 Возвращает new ValueTask()
```

<a id="sym-14138"></a>

## Clear

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 339 · method

```
Clear()
```

AST · строки 339–340

```
340 Результат выражения — _memoryWriter.Clear()
```

<a id="sym-14139"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 343 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 343–344

```
344 Результат выражения — Task.CompletedTask
```

<a id="sym-14140"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 347 · method

```
Fork()
```

AST · строки 347–348

```
348 Результат выражения — new MemoryBlobWriter(Options)
```

<a id="sym-14141"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 351 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 351–352

```
352 Результат выражения — _memoryWriter.GetMemory(usedSize, desiredSize)
```

<a id="sym-14142"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IBlobWriter.cs, строка 355 · method

```
WriteBlobAsync(BlobType type, int size, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases, CancellationToken cancellationToken)
```

AST · строки 355–360

```
357 Объявляет — Memory<byte> memory = _memoryWriter.GetMemoryAndAdvance(size);
358 Объявляет — BlobData data = new(type, memory.ToArray(), [.. imports]);
359 Возвращает new ValueTask<IHashedBlobRef>(new BlobRef(++_nextIndex, data))
```

<a id="sym-14143"></a>

## HashedBlobRefValue

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 32 · method

```
HashedBlobRefValue(IoHash Hash, BlobLocator Locator)
```

Комментарий исходника

```
<summary>
Contains the value for a blob ref
</summary>
```

<a id="sym-14144"></a>

## HashedBlobRefImpl

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 47 · method

```
HashedBlobRefImpl(IoHash hash, IBlobRef handle)
```

Границы Ctags · строки 47–51

```
49 Записывает в _hash значение hash
50 Записывает в _handle значение handle
```

<a id="sym-14145"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 53 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 53–54

```
54 Результат выражения — _handle.FlushAsync(cancellationToken)
```

<a id="sym-14146"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 56 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 56–57

```
57 Результат выражения — _handle.ReadBlobDataAsync(cancellationToken)
```

<a id="sym-14147"></a>

## HashedBlobRefImpl

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 69 · method

```
HashedBlobRefImpl(IoHash hash, IBlobRef handle, BlobSerializerOptions options)
```

Границы Ctags · строки 69–73

```
72 Записывает в _options значение options
```

<a id="sym-14148"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 82 · method

```
Create(IoHash hash, IBlobRef handle)
```

AST · строки 82–83

```
83 Результат выражения — new HashedBlobRefImpl(hash, handle)
```

<a id="sym-14149"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 92 · method

```
Create(IHashedBlobRef blobRef, BlobSerializerOptions? options = null)
```

AST · строки 92–93

```
93 Результат выражения — new HashedBlobRefImpl<T>(blobRef.Hash, blobRef, options ?? BlobSerializerOptions.Default)
```

<a id="sym-14150"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 103 · method

```
Create(IoHash hash, IBlobRef handle, BlobSerializerOptions? options = null)
```

AST · строки 103–104

```
104 Результат выражения — new HashedBlobRefImpl<T>(hash, handle, options ?? BlobSerializerOptions.Default)
```

<a id="sym-14151"></a>

## GetRefValue

Source/Programs/Shared/EpicGames.Horde/Storage/IHashedBlobRef.cs, строка 115 · method

```
GetRefValue(this IHashedBlobRef blobRef)
```

AST · строки 115–118

```
117 Возвращает new HashedBlobRefValue(blobRef.Hash, blobRef.GetLocator())
```

<a id="sym-14152"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 29 · method

```
OpenAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Attempts to open a read stream for the given path.
</summary>
<param name="key">Relative path within the bucket</param>
<param name="offset">Offset to start reading from</param>
<param name="length">Length of data to read</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns></returns>
```

<a id="sym-14153"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 39 · method

```
ReadAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Reads an object into memory and returns a handle to it.
</summary>
<param name="key">Path to the file</param>
<param name="offset">Offset of the data to retrieve</param>
<param name="length">Length of the data</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Handle to the data. Must be disposed by the caller.</returns>
```

<a id="sym-14154"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 48 · method

```
WriteAsync(ObjectKey key, Stream stream, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Writes a stream to the storage backend. If the stream throws an exception during read, the write will be aborted.
</summary>
<param name="key">Path to write to</param>
<param name="stream">Stream to write</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path to the uploaded object</returns>
```

<a id="sym-14155"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 56 · method

```
ExistsAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Tests whether the given path exists
</summary>
<param name="key">Relative path within the bucket</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the object exists</returns>
```

<a id="sym-14156"></a>

## GetSizeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 64 · method

```
GetSizeAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets the size of a particular object
</summary>
<param name="key">Relative path within the bucket</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Size of the object, or -1 if it does not exist</returns>
```

<a id="sym-14157"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 72 · method

```
DeleteAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Deletes a file with the given path
</summary>
<param name="key">Relative path within the bucket</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Async task</returns>
```

<a id="sym-14158"></a>

## TryGetReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 80 · method

```
TryGetReadRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a HTTP redirect for a read request
</summary>
<param name="key">Path to read from</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path to upload the data to</returns>
```

<a id="sym-14159"></a>

## TryGetWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 88 · method

```
TryGetWriteRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a HTTP redirect for a write request
</summary>
<param name="key">Path to read from</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path for retrieval, and URI to upload the data to</returns>
```

<a id="sym-14160"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 93 · method

```
GetStats(StorageStats stats)
```

Комментарий исходника

```
<summary>
Gets stats for this storage backend
</summary>
```

<a id="sym-14161"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 116 · method

```
OpenAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken)
```

AST · строки 116–116

```
116 Результат выражения — _inner.OpenAsync(key, offset, length, cancellationToken)
```

<a id="sym-14162"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 117 · method

```
ReadAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken)
```

AST · строки 117–117

```
117 Результат выражения — _inner.ReadAsync(key, offset, length, cancellationToken)
```

<a id="sym-14163"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 118 · method

```
WriteAsync(ObjectKey key, Stream stream, CancellationToken cancellationToken)
```

AST · строки 118–118

```
118 Результат выражения — _inner.WriteAsync(key, stream, cancellationToken)
```

<a id="sym-14164"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 119 · method

```
DeleteAsync(ObjectKey path, CancellationToken cancellationToken)
```

AST · строки 119–119

```
119 Результат выражения — _inner.DeleteAsync(path, cancellationToken)
```

<a id="sym-14165"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 120 · method

```
ExistsAsync(ObjectKey path, CancellationToken cancellationToken)
```

AST · строки 120–120

```
120 Результат выражения — _inner.ExistsAsync(path, cancellationToken)
```

<a id="sym-14166"></a>

## GetSizeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 121 · method

```
GetSizeAsync(ObjectKey path, CancellationToken cancellationToken)
```

AST · строки 121–121

```
121 Результат выражения — _inner.GetSizeAsync(path, cancellationToken)
```

<a id="sym-14167"></a>

## TryGetReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 122 · method

```
TryGetReadRedirectAsync(ObjectKey path, CancellationToken cancellationToken = default)
```

AST · строки 122–122

```
122 Результат выражения — _inner.TryGetReadRedirectAsync(path, cancellationToken)
```

<a id="sym-14168"></a>

## TryGetWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 123 · method

```
TryGetWriteRedirectAsync(ObjectKey path, CancellationToken cancellationToken = default)
```

AST · строки 123–123

```
123 Результат выражения — _inner.TryGetWriteRedirectAsync(path, cancellationToken)
```

<a id="sym-14169"></a>

## ForType

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 131 · method

```
ForType(this IObjectStore store)
```

AST · строки 131–132

```
132 Результат выражения — new TypedObjectStore<T>(store)
```

<a id="sym-14170"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 141 · method

```
OpenAsync(this IObjectStore store, ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 141–142

```
142 Результат выражения — store.OpenAsync(key, 0, null, cancellationToken)
```

<a id="sym-14171"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 151 · method

```
ReadAsync(this IObjectStore store, ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 151–152

```
152 Результат выражения — store.ReadAsync(key, 0, null, cancellationToken)
```

<a id="sym-14172"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IObjectStore.cs, строка 162 · method

```
WriteAsync(this IObjectStore store, ObjectKey locator, ReadOnlyMemory<byte> data, CancellationToken cancellationToken = default)
```

AST · строки 162–166

```
164 Объявляет — using ReadOnlyMemoryStream stream = new(data);
165 Операция — await store.WriteAsync(locator, stream, cancellationToken)
```

<a id="sym-14173"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 35 · method

```
OpenBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Attempts to open a read stream for the given path.
</summary>
<param name="locator">Relative path within the bucket</param>
<param name="offset">Offset to start reading from</param>
<param name="length">Length of data to read</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns></returns>
```

<a id="sym-14174"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 45 · method

```
ReadBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Reads an object into memory and returns a handle to it.
</summary>
<param name="locator">Path to the file</param>
<param name="offset">Offset of the data to retrieve</param>
<param name="length">Length of the data</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Handle to the data. Must be disposed by the caller.</returns>
```

<a id="sym-14175"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 55 · method

```
WriteBlobAsync(Stream stream, IReadOnlyCollection<BlobLocator> imports, string? prefix = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Writes a stream to the storage backend. If the stream throws an exception during read, the write will be aborted.
</summary>
<param name="stream">Data stream</param>
<param name="imports">List of referenced blobs</param>
<param name="prefix">Path prefix for the uploaded data</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path to the uploaded object</returns>
```

<a id="sym-14176"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 65 · method

```
WriteBlobAsync(BlobLocator locator, Stream stream, IReadOnlyCollection<BlobLocator> imports, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Writes a stream to the storage backend. If the stream throws an exception during read, the write will be aborted.
</summary>s
<param name="locator">Locator for the new blob</param>
<param name="stream">Data stream</param>
<param name="imports">Imported blobs. If omitted, the backend will parse them from the stream data.</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path to the uploaded object</returns>
```

<a id="sym-14177"></a>

## TryGetBlobReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 73 · method

```
TryGetBlobReadRedirectAsync(BlobLocator locator, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a HTTP redirect for a read request
</summary>
<param name="locator">Path to read from</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path to upload the data to</returns>
```

<a id="sym-14178"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 82 · method

```
TryGetBlobWriteRedirectAsync(BlobLocator locator, IReadOnlyCollection<BlobLocator> imports, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a HTTP redirect for a write request
</summary>
<param name="locator">Path to write to</param>
<param name="imports">Imports for this blob</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path for retrieval, and URI to upload the data to</returns>
```

<a id="sym-14179"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 91 · method

```
TryGetBlobWriteRedirectAsync(IReadOnlyCollection<BlobLocator> imports, string? prefix = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a HTTP redirect for a write request
</summary>
<param name="imports">Imports for this blob</param>
<param name="prefix">Prefix for the uploaded data</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Path for retrieval, and URI to upload the data to</returns>
```

<a id="sym-14180"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 104 · method

```
FindAliasesAsync(string name, int? maxResults = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Finds blobs with the given alias. Unlike refs, aliases do not serve as GC roots.
</summary>
<param name="name">Alias for the blob</param>
<param name="maxResults">Maximum number of aliases to return</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Blobs matching the given handle</returns>
```

<a id="sym-14181"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 117 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Reads data for a ref from the store
</summary>
<param name="name">The ref name</param>
<param name="cacheTime">Minimum coherency for any cached value to be returned</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Blob pointed to by the ref</returns>
```

<a id="sym-14182"></a>

## UpdateMetadataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 127 · method

```
UpdateMetadataAsync(UpdateMetadataRequest request, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Batch request to update metadata
</summary>
<param name="request">Options for the update</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns></returns>
```

<a id="sym-14183"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 132 · method

```
GetStats(StorageStats stats)
```

Комментарий исходника

```
<summary>
Gets stats for this storage backend
</summary>
```

<a id="sym-14184"></a>

## CreateUniqueLocator

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 155 · method

```
CreateUniqueLocator(string? prefix)
```

AST · строки 155–165

```
157 Объявляет — StringBuilder builder = new(prefix);
158 Если builder.Length > 0 && builder[^1] != '/'
160   Вызывает builder.Append('/')
162 Вызывает builder.Append(s_sessionPrefix)
163 Вызывает builder.Append(Interlocked.Increment(ref s_increment))
164 Возвращает new BlobLocator(builder.ToString())
```

<a id="sym-14185"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 180 · method

```
OpenBlobAsync(this IStorageBackend storageBackend, BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 180–180

```
180 Результат выражения — storageBackend.OpenBlobAsync(locator, 0, null, cancellationToken)
```

<a id="sym-14186"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 189 · method

```
ReadBlobAsync(this IStorageBackend storageBackend, BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 189–189

```
189 Результат выражения — storageBackend.ReadBlobAsync(locator, 0, null, cancellationToken)
```

<a id="sym-14187"></a>

## ReadBytesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 198 · method

```
ReadBytesAsync(this IStorageBackend storageBackend, BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 198–202

```
200 Объявляет — using IReadOnlyMemoryOwner<byte> storageObject = await storageBackend.ReadBlobAsync(locator, cancellationToken);
201 Возвращает storageObject.Memory.ToArray()
```

<a id="sym-14188"></a>

## WriteBytesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageBackend.cs, строка 212 · method

```
WriteBytesAsync(this IStorageBackend storageBackend, ReadOnlyMemory<byte> data, IReadOnlyCollection<BlobLocator> imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 212–218

```
214 Область использования — using (ReadOnlyMemoryStream stream = new(data))
216   Возвращает await storageBackend.WriteBlobAsync(stream, imports, prefix, cancellationToken)
```

<a id="sym-14189"></a>

## TryGetNamespace

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageClient.cs, строка 17 · method

```
TryGetNamespace(NamespaceId namespaceId)
```

Комментарий исходника

```
<summary>
Creates a storage namespace for the given id
</summary>
<param name="namespaceId">Namespace to manipulate</param>
<returns>Storage namespace instance. May be null if the namespace does not exist.</returns>
```

<a id="sym-14190"></a>

## GetNamespace

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageClient.cs, строка 28 · method

```
GetNamespace(this IStorageClient storageClient, NamespaceId namespaceId)
```

AST · строки 28–36

```
30 Объявляет — IStorageNamespace? storageNamespace = storageClient.TryGetNamespace(namespaceId);
31 Если storageNamespace == null
33   Выбрасывает исключение — throw new InvalidOperationException($"No namespace '{namespaceId}' is configured");
35 Возвращает storageNamespace
```

<a id="sym-14191"></a>

## CreateWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 31 · method

```
CreateWriter(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Creates a writer for updating the namespace
</summary>
<param name="cancellationToken">Cancellation token for async writing. The writer will flush on dispose unless this cancellation token is signalled.</param>
<returns>New writer instance</returns>
```

<a id="sym-14192"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 40 · method

```
CreateBlobRef(BlobLocator locator)
```

Комментарий исходника

```
<summary>
Creates a new blob handle by parsing a locator
</summary>
<param name="locator">Path to the blob</param>
<returns>New handle to the blob</returns>
```

<a id="sym-14193"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 49 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Creates a new writer for storage blobs
</summary>
<param name="basePath">Base path for any nodes written from the writer.</param>
<param name="serializerOptions">Options for serializing classes</param>
<param name="cancellationToken">Cancellation token used for any buffered blob writes. Blob writers will flush on close, unless this cancellation token is signalled.</param>
<returns>New writer instance. Must be disposed after use.</returns>
```

<a id="sym-14194"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 62 · method

```
FindAliasesAsync(string name, int? maxResults = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Finds blobs with the given alias. Unlike refs, aliases do not serve as GC roots.
</summary>
<param name="name">Alias for the blob</param>
<param name="maxResults">Maximum number of aliases to return</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Blobs matching the given handle</returns>
```

<a id="sym-14195"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 75 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Reads data for a ref from the store
</summary>
<param name="name">The ref name</param>
<param name="cacheTime">Minimum coherency for any cached value to be returned</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Blob pointed to by the ref</returns>
```

<a id="sym-14196"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 82 · method

```
GetStats(StorageStats stats)
```

Комментарий исходника

```
<summary>
Gets a snapshot of the stats for the storage namespace.
</summary>
```

<a id="sym-14197"></a>

## RefCacheTime

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 89 · method

```
RefCacheTime(DateTime Utc)
```

AST · строки 89–123

```
100 Инициализирует — : this(DateTime.UtcNow - age)
100 Пустое тело функции.
```

<a id="sym-14198"></a>

## Add

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 138 · method

```
Add(string name, long value)
```

AST · строки 138–138

```
138 Результат выражения — Values.Add((name, value))
```

<a id="sym-14199"></a>

## Print

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 143 · method

```
Print(ILogger logger)
```

AST · строки 143–149

```
145 Перебор — foreach ((string key, long value) in Values)
147   Вызывает logger.LogInformation("{Key}: {Value:n0}", key, value)
```

<a id="sym-14200"></a>

## GetDelta

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 154 · method

```
GetDelta(StorageStats initial, StorageStats finish)
```

AST · строки 154–166

```
156 Объявляет — StorageStats result = new();
158 Объявляет — Dictionary<string, long> initialValues = initial.Values.ToDictionary(x => x.Item1, x => x.Item2, StringComparer.Ordinal);
159 Перебор — foreach ((string name, long value) in finish.Values.ToArray())
161   Вызывает initialValues.TryGetValue(name, out long otherValue)
162   Вызывает result.Add(name, value - otherValue)
165 Возвращает result
```

<a id="sym-14201"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 183 · method

```
CreateBlobRef(this IStorageNamespace storageNamespace, BlobLocator locator, BlobSerializerOptions? serializerOptions = null)
```

AST · строки 183–184

```
184 Результат выражения — storageNamespace.CreateBlobRef(locator).ForType<T>(serializerOptions)
```

<a id="sym-14202"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 193 · method

```
CreateBlobRef(this IStorageNamespace storageNamespace, IoHash hash, BlobLocator locator)
```

AST · строки 193–194

```
194 Результат выражения — HashedBlobRef.Create(hash, storageNamespace.CreateBlobRef(locator))
```

<a id="sym-14203"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 204 · method

```
CreateBlobRef(this IStorageNamespace storageNamespace, IoHash hash, BlobLocator locator, BlobSerializerOptions? serializerOptions = null)
```

AST · строки 204–205

```
205 Результат выражения — HashedBlobRef.Create<T>(hash, storageNamespace.CreateBlobRef(locator), serializerOptions)
```

<a id="sym-14204"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 210 · method

```
CreateBlobRef(this IStorageNamespace storageNamespace, HashedBlobRefValue refValue)
```

AST · строки 210–211

```
211 Результат выражения — storageNamespace.CreateBlobRef(refValue.Hash, refValue.Locator)
```

<a id="sym-14205"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 216 · method

```
CreateBlobRef(this IStorageNamespace storageNamespace, HashedBlobRefValue refValue, BlobSerializerOptions? options)
```

AST · строки 216–217

```
217 Результат выражения — storageNamespace.CreateBlobRef<T>(refValue.Hash, refValue.Locator, options)
```

<a id="sym-14206"></a>

## NamedBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 225 · method

```
NamedBlobRef(IStorageNamespace storageNamespace, RefName name, RefCacheTime cacheTime = default)
```

Границы Ctags · строки 225–230

```
227 Записывает в _storageNamespace значение storageNamespace
228 Записывает в _name значение name
229 Записывает в _cacheTime значение cacheTime
```

<a id="sym-14207"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 234 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 234–235

```
235 Результат выражения — default
```

<a id="sym-14208"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 237 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 237–241

```
239 Объявляет — IHashedBlobRef handle = await _storageNamespace.ReadRefAsync(_name, _cacheTime, cancellationToken);
240 Возвращает await handle.ReadBlobDataAsync(cancellationToken)
```

<a id="sym-14209"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 243 · method

```
TryGetLocator([NotNullWhen(true)] out BlobLocator locator)
```

AST · строки 243–247

```
245 Записывает в locator значение default
246 Возвращает false
```

<a id="sym-14210"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 257 · method

```
CreateBlobRef(this IStorageNamespace storageNamespace, RefName name, RefCacheTime cacheTime = default)
```

AST · строки 257–258

```
258 Результат выражения — new NamedBlobRef(storageNamespace, name, cacheTime)
```

<a id="sym-14211"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 268 · method

```
CreateBlobRef(this IStorageNamespace storageNamespace, RefName name, RefCacheTime cacheTime = default, BlobSerializerOptions? serializerOptions = null)
```

AST · строки 268–269

```
269 Результат выражения — CreateBlobRef(storageNamespace, name, cacheTime).ForType<T>(serializerOptions)
```

<a id="sym-14212"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 276 · method

```
CreateBlobWriter(this IStorageNamespace store, RefName refName)
```

AST · строки 276–277

```
277 Результат выражения — store.CreateBlobWriter(refName.ToString())
```

<a id="sym-14213"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 292 · method

```
AddAliasAsync(this IStorageNamespace store, string name, IBlobRef handle, int rank = 0, ReadOnlyMemory<byte> data = default, CancellationToken cancellationToken = default)
```

AST · строки 292–296

```
294 Объявляет — await using IStorageWriter writer = store.CreateWriter(cancellationToken);
295 Операция — await writer.AddAliasAsync(name, handle, rank, data, cancellationToken)
```

<a id="sym-14214"></a>

## RemoveAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 305 · method

```
RemoveAliasAsync(this IStorageNamespace store, string name, IBlobRef handle, CancellationToken cancellationToken = default)
```

AST · строки 305–309

```
307 Объявляет — await using IStorageWriter writer = store.CreateWriter(cancellationToken);
308 Операция — await writer.RemoveAliasAsync(name, handle, cancellationToken)
```

<a id="sym-14215"></a>

## FindAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 318 · method

```
FindAliasAsync(this IStorageNamespace store, string name, CancellationToken cancellationToken = default)
```

AST · строки 318–322

```
320 Объявляет — BlobAlias[] aliases = await store.FindAliasesAsync(name, 1, cancellationToken);
321 Возвращает aliases.FirstOrDefault()
```

<a id="sym-14216"></a>

## RefExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 336 · method

```
RefExistsAsync(this IStorageNamespace store, RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 336–340

```
338 Объявляет — IBlobRef? target = await store.TryReadRefAsync(name, cacheTime, cancellationToken);
339 Возвращает target != null
```

<a id="sym-14217"></a>

## ReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 350 · method

```
ReadRefAsync(this IStorageNamespace store, RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 350–354

```
352 Объявляет — IHashedBlobRef? refTarget = await store.TryReadRefAsync(name, cacheTime, cancellationToken);
353 Возвращает refTarget ?? throw new RefNameNotFoundException(name)
```

<a id="sym-14218"></a>

## AddRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 365 · method

```
AddRefAsync(this IStorageNamespace store, RefName name, IHashedBlobRef target, RefOptions? options = null, CancellationToken cancellationToken = default)
```

AST · строки 365–369

```
367 Объявляет — await using IStorageWriter writer = store.CreateWriter(cancellationToken);
368 Операция — await writer.AddRefAsync(name, target, options, cancellationToken)
```

<a id="sym-14219"></a>

## RemoveRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 377 · method

```
RemoveRefAsync(this IStorageNamespace store, RefName name, CancellationToken cancellationToken = default)
```

AST · строки 377–381

```
379 Объявляет — await using IStorageWriter writer = store.CreateWriter(cancellationToken);
380 Операция — await writer.RemoveRefAsync(name, cancellationToken)
```

<a id="sym-14220"></a>

## WriteRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 385 · method

```
WriteRefAsync(this IStorageNamespace store, RefName name, IHashedBlobRef target, RefOptions? options = null, CancellationToken cancellationToken = default)
```

AST · строки 385–386

```
386 Результат выражения — AddRefAsync(store, name, target, options, cancellationToken)
```

<a id="sym-14221"></a>

## DeleteRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 390 · method

```
DeleteRefAsync(this IStorageNamespace store, RefName name, CancellationToken cancellationToken = default)
```

AST · строки 390–391

```
391 Результат выражения — RemoveRefAsync(store, name, cancellationToken)
```

<a id="sym-14222"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageNamespace.cs, строка 398 · method

```
GetStats(this IStorageNamespace store)
```

AST · строки 398–403

```
400 Объявляет — StorageStats stats = new();
401 Вызывает store.GetStats(stats)
402 Возвращает stats
```

<a id="sym-14223"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 22 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null)
```

Комментарий исходника

```
<summary>
Creates a new writer for storage blobs
</summary>
<param name="basePath">Base path for any nodes written from the writer.</param>
<param name="serializerOptions">Options for serializing classes</param>
<returns>New writer instance. Must be disposed after use.</returns>
```

<a id="sym-14224"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 36 · method

```
AddAliasAsync(string name, IBlobRef handle, int rank = 0, ReadOnlyMemory<byte> data = default, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Adds an alias to a given blob
</summary>
<param name="name">Alias for the blob</param>
<param name="handle">Locator for the blob</param>
<param name="rank">Rank for this alias. In situations where an alias has multiple mappings, the alias with the highest rank will be returned by default.</param>
<param name="data">Additional data to be stored inline with the alias</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-14225"></a>

## RemoveAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 44 · method

```
RemoveAliasAsync(string name, IBlobRef handle, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Removes an alias from a blob
</summary>
<param name="name">Name of the alias</param>
<param name="handle">Locator for the blob</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-14226"></a>

## AddRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 58 · method

```
AddRefAsync(RefName name, IHashedBlobRef target, RefOptions? options = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Adds a new ref to the store
</summary>
<param name="name">Ref to write</param>
<param name="target">Handle to the target blob</param>
<param name="options">Options for the new ref</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Unique identifier for the blob</returns>
```

<a id="sym-14227"></a>

## RemoveRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 65 · method

```
RemoveRefAsync(RefName name, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Removes a ref from the store
</summary>
<param name="name">The ref identifier</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-14228"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 73 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Flush any buffered writes
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-14229"></a>

## StorageWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 88 · method

```
StorageWriter(IStorageBackend storageBackend, CancellationToken cancellationToken = default)
```

Границы Ctags · строки 88–92

```
90 Записывает в _storageBackend значение storageBackend
91 Записывает в _cancellationToken значение cancellationToken
```

<a id="sym-14230"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 95 · method

```
DisposeAsync()
```

AST · строки 95–99

```
97 Операция — await FlushAsync(_cancellationToken)
98 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-14231"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 102 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null)
```

AST · строки 102–103

```
103 Результат выражения — CreateBlobWriter(basePath, serializerOptions, _cancellationToken)
```

<a id="sym-14232"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 106 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null, CancellationToken cancellationToken = default)
```

Явное объявление · строки 106–106

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14233"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 111 · method

```
AddAliasAsync(string name, IBlobRef handle, int rank = 0, ReadOnlyMemory<byte> data = default, CancellationToken cancellationToken = default)
```

AST · строки 111–116

```
113 Операция — await handle.FlushAsync(cancellationToken)
114 Вызывает _request.AddAliases.Add(new AddAliasRequest { Name = name, Rank = rank, Data = data.ToArray(), Target = handle.GetLocator() })
115 Операция — await CheckForFlushAsync(cancellationToken)
```

<a id="sym-14234"></a>

## RemoveAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 119 · method

```
RemoveAliasAsync(string name, IBlobRef handle, CancellationToken cancellationToken = default)
```

AST · строки 119–124

```
121 Операция — await handle.FlushAsync(cancellationToken)
122 Вызывает _request.RemoveAliases.Add(new RemoveAliasRequest { Name = name, Target = handle.GetLocator() })
123 Операция — await CheckForFlushAsync(cancellationToken)
```

<a id="sym-14235"></a>

## AddRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 131 · method

```
AddRefAsync(RefName name, IHashedBlobRef target, RefOptions? options = null, CancellationToken cancellationToken = default)
```

AST · строки 131–137

```
133 Операция — await target.FlushAsync(cancellationToken)
134 Записывает в options значение (options != null) ? new RefOptions(options.Lifetime, options.Extend) : null
135 Вызывает _request.AddRefs.Add(new AddRefRequest { RefName = name, Hash = target.Hash, Target = target.GetLocator(), Options = options })
136 Операция — await CheckForFlushAsync(cancellationToken)
```

<a id="sym-14236"></a>

## RemoveRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 140 · method

```
RemoveRefAsync(RefName name, CancellationToken cancellationToken = default)
```

AST · строки 140–144

```
142 Вызывает _request.RemoveRefs.Add(new RemoveRefRequest { RefName = name })
143 Операция — await CheckForFlushAsync(cancellationToken)
```

<a id="sym-14237"></a>

## CheckForFlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 148 · method

```
CheckForFlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 148–155

```
150 Объявляет — int numItems = _request.AddAliases.Count + _request.RemoveAliases.Count + _request.AddRefs.Count + _request.RemoveRefs.Count;
151 Если numItems >= 100
153   Операция — await FlushAsync(cancellationToken)
```

<a id="sym-14238"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/IStorageWriter.cs, строка 158 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 158–165

```
160 Если _request.AddAliases.Count > 0 || _request.RemoveAliases.Count > 0 || _request.AddRefs.Count > 0 || _request.RemoveRefs.Count > 0
162   Операция — await _storageBackend.UpdateMetadataAsync(_request, cancellationToken)
163   Записывает в _request значение new UpdateMetadataRequest()
```

<a id="sym-14239"></a>

## Handle

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 30 · method

```
Handle(KeyValueStorageNamespace keyValueStorageNamespace, BlobLocator locator)
```

Границы Ctags · строки 30–34

```
32 Записывает в _keyValueStorageNamespace значение keyValueStorageNamespace
33 Записывает в _locator значение locator
```

<a id="sym-14240"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 37 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 37–37

```
37 Результат выражения — default
```

<a id="sym-14241"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 40 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 40–40

```
40 Результат выражения — _keyValueStorageNamespace.ReadBlobAsync(_locator, cancellationToken)
```

<a id="sym-14242"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 43 · method

```
TryGetLocator(out BlobLocator locator)
```

AST · строки 43–47

```
45 Записывает в locator значение _locator
46 Возвращает true
```

<a id="sym-14243"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 53 · method

```
GetHashCode()
```

AST · строки 53–53

```
53 Результат выражения — _locator.GetHashCode()
```

<a id="sym-14244"></a>

## StorageWriterImpl

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 60 · method

```
StorageWriterImpl(KeyValueStorageNamespace keyValueStorageNamespace, IStorageBackend storageBackend, CancellationToken cancellationToken)
```

Границы Ctags · строки 60–64

```
63 Записывает в _keyValueStorageNamespace значение keyValueStorageNamespace
```

<a id="sym-14245"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 67 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null, CancellationToken cancellationToken = default)
```

AST · строки 67–68

```
68 Результат выражения — _keyValueStorageNamespace.CreateBlobWriter(basePath, serializerOptions, cancellationToken)
```

<a id="sym-14246"></a>

## BlobWriterImpl

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 81 · method

```
BlobWriterImpl(KeyValueStorageNamespace outer, string? basePath, BlobSerializerOptions? options)
```

Границы Ctags · строки 81–91

```
84 Записывает в _outer значение outer
85 Записывает в _basePath значение basePath ?? String.Empty
87 Если !_basePath.EndsWith('/')
89   Обновляет _basePath операцией += с "/"
```

<a id="sym-14247"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 94 · method

```
DisposeAsync()
```

AST · строки 94–94

```
94 Результат выражения — new()
```

<a id="sym-14248"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 97 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 97–97

```
97 Результат выражения — Task.CompletedTask
```

<a id="sym-14249"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 100 · method

```
Fork()
```

AST · строки 100–100

```
100 Результат выражения — new BlobWriterImpl(_outer, _basePath, Options)
```

<a id="sym-14250"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 103 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 103–113

```
105 Если _offset + desiredSize > _data.Length
107   Объявляет — byte[] newData = new byte[(desiredSize + 4095) & ~4095];
108   Вызывает _data.AsSpan(_offset, usedSize).CopyTo(newData)
109   Записывает в _data значение newData
110   Записывает в _offset значение 0
112 Возвращает _data.AsMemory(_offset)
```

<a id="sym-14251"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 116 · method

```
WriteBlobAsync(BlobType type, int size, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases, CancellationToken cancellationToken = default)
```

AST · строки 116–129

```
118 Объявляет — ReadOnlyMemory<byte> data = _data.AsMemory(_offset, size);
119 Обновляет _offset операцией += с size
121 Объявляет — using ReadOnlyMemoryStream stream = new(data);
123 Объявляет — IHashedBlobRef handle = await _outer.WriteBlobAsync(type, stream, imports, _basePath, cancellationToken);
124 Перебор — foreach (AliasInfo aliasInfo in aliases)
126   Операция — await _outer.AddAliasAsync(aliasInfo.Name, handle, aliasInfo.Rank, aliasInfo.Data, cancellationToken)
128 Возвращает handle
```

<a id="sym-14252"></a>

## KeyValueStorageNamespace

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 140 · method

```
KeyValueStorageNamespace(IStorageBackend backend)
```

Границы Ctags · строки 140–143

```
142 Записывает в _backend значение backend
```

<a id="sym-14253"></a>

## CreateInMemory

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 148 · method

```
CreateInMemory()
```

AST · строки 148–148

```
148 Результат выражения — new(new MemoryStorageBackend())
```

<a id="sym-14254"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 161 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? options = null, CancellationToken cancellationToken = default)
```

AST · строки 161–162

```
162 Результат выражения — new BlobWriterImpl(this, basePath, options)
```

<a id="sym-14255"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 165 · method

```
ReadBlobAsync(BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 165–171

```
167 Объявляет — IReadOnlyMemoryOwner<byte> owner = await _backend.ReadBlobAsync(locator, cancellationToken);
168 Объявляет — EncodedBlobData encodedData = new(owner.Memory.ToArray());
170 Возвращает new BlobDataWithOwner(encodedData.Type, encodedData.Payload, [.. encodedData.Imports.Select(x => CreateBlobRef(x))], owner)
```

<a id="sym-14256"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 174 · method

```
WriteBlobAsync(BlobType type, Stream stream, IReadOnlyList<IBlobRef> imports, string? basePath = null, CancellationToken cancellationToken = default)
```

AST · строки 174–185

```
176 Объявляет — BlobLocator[] locators = [.. imports.ConvertAll(x => x.GetLocator())];
177 Объявляет — byte[] payload = await stream.ReadAllBytesAsync(cancellationToken);
178 Объявляет — byte[] encodedData = EncodedBlobData.Create(type, locators, payload);
180 Объявляет — using ReadOnlyMemoryStream encodedStream = new(encodedData);
181 Объявляет — BlobLocator locator = await _backend.WriteBlobAsync(encodedStream, locators, basePath, cancellationToken);
183 Объявляет — IoHash hash = IoHash.Compute(payload);
184 Возвращает HashedBlobRef.Create(hash, CreateBlobRef(locator))
```

<a id="sym-14257"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 192 · method

```
FindAliasesAsync(string name, int? maxResults = null, CancellationToken cancellationToken = default)
```

AST · строки 192–196

```
194 Объявляет — BlobAliasLocator[] locators = await _backend.FindAliasesAsync(name, maxResults, cancellationToken);
195 Возвращает [.. locators.Select(x => new BlobAlias(CreateBlobRef(x.Target), x.Rank, x.Data))]
```

<a id="sym-14258"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/KeyValueStorageNamespace.cs, строка 203 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 203–211

```
205 Объявляет — HashedBlobRefValue? value = await _backend.TryReadRefAsync(name, cacheTime, cancellationToken);
206 Если value == null
208   Возвращает null
210 Возвращает this.CreateBlobRef(value.Hash, value.Locator)
```

<a id="sym-14259"></a>

## NamespaceId

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 30 · method

```
NamespaceId(string text)
```

Границы Ctags · строки 30–33

```
32 Пустое тело функции.
```

<a id="sym-14260"></a>

## NamespaceId

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 39 · method

```
NamespaceId(Utf8String text)
```

Границы Ctags · строки 39–42

```
41 Записывает в Text значение new StringId(text)
```

<a id="sym-14261"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 48 · method

```
GetHashCode()
```

AST · строки 48–48

```
48 Результат выражения — Text.GetHashCode()
```

<a id="sym-14262"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 54 · method

```
ToString()
```

AST · строки 54–54

```
54 Результат выражения — Text.ToString()
```

<a id="sym-14263"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 57 · method

```
operator ==(NamespaceId left, NamespaceId right)
```

Комментарий исходника

```
<inheritdoc cref="StringId.op_Equality"/>
```

<a id="sym-14264"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 60 · method

```
operator !=(NamespaceId left, NamespaceId right)
```

Комментарий исходника

```
<inheritdoc cref="StringId.op_Inequality"/>
```

<a id="sym-14265"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 69 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 69–69

```
69 Результат выражения — new(new Utf8String(reader.GetUtf8String().ToArray()))
```

<a id="sym-14266"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/NamespaceId.cs, строка 72 · method

```
Write(Utf8JsonWriter writer, NamespaceId value, JsonSerializerOptions options)
```

AST · строки 72–72

```
72 Результат выражения — writer.WriteStringValue(value.Text.Span)
```

<a id="sym-14267"></a>

## CbNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/CbNode.cs, строка 36 · method

```
CbNode(CbObject obj, IReadOnlyList<IBlobRef> imports)
```

Границы Ctags · строки 36–40

```
38 Записывает в Object значение obj
39 Записывает в Imports значение imports
```

<a id="sym-14268"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/CbNode.cs, строка 48 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 48–52

```
50 Объявляет — CbObject obj = new(reader.GetMemory().ToArray());
51 Возвращает new CbNode(obj, [.. reader.Imports])
```

<a id="sym-14269"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/CbNode.cs, строка 55 · method

```
Write(IBlobWriter writer, CbNode value, BlobSerializerOptions options)
```

AST · строки 55–59

```
57 Вызывает writer.WriteFixedLengthBytes(value.Object.GetView().Span)
58 Возвращает BlobType
```

<a id="sym-14270"></a>

## CopyToStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 32 · method

```
CopyToStreamAsync(Stream outputStream, BlobSerializerOptions? options = null, CancellationToken cancellationToken = default)
```

Явное объявление · строки 32–32

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14271"></a>

## OpenAsStream

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 45 · method

```
OpenAsStream(this IBlobRef<ChunkedDataNode> handle, long? length = null)
```

AST · строки 45–46

```
46 Результат выражения — new ChunkedDataStream(handle, length)
```

<a id="sym-14272"></a>

## CopyToStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 54 · method

```
CopyToStreamAsync(this IBlobRef<ChunkedDataNode> handle, Stream outputStream, CancellationToken cancellationToken = default)
```

AST · строки 54–69

```
56 Объявляет — using BlobData blobData = await handle.ReadBlobDataAsync(cancellationToken);
57 Если blobData.Type.Guid == LeafChunkedDataNode.BlobTypeGuid
59   Операция — await LeafChunkedDataNode.CopyToStreamAsync(blobData, outputStream, cancellationToken)
61 Иначе
61   Если blobData.Type.Guid == InteriorChunkedDataNode.BlobTypeGuid
63     Операция — await InteriorChunkedDataNode.CopyToStreamAsync(blobData, outputStream, cancellationToken)
66   Иначе
67     Выбрасывает исключение — throw new ArgumentException($"Unexpected {nameof(ChunkedDataNode)} type found.");
```

<a id="sym-14273"></a>

## CopyToFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 78 · method

```
CopyToFileAsync(this IBlobRef<ChunkedDataNode> handle, FileInfo file, CancellationToken cancellationToken)
```

AST · строки 78–88

```
80 Если file.Exists && (file.Attributes & FileAttributes.ReadOnly) != 0
82   Обновляет file.Attributes операцией &= с ~FileAttributes.ReadOnly
84 Область использования — using (FileStream stream = file.Open(FileMode.Create, FileAccess.Write, FileShare.Read))
86   Операция — await CopyToStreamAsync(handle, stream, cancellationToken)
```

<a id="sym-14274"></a>

## ReadAllBytesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 95 · method

```
ReadAllBytesAsync(this IBlobRef<ChunkedDataNode> handle, CancellationToken cancellationToken = default)
```

AST · строки 95–99

```
97 Объявляет — using Stream stream = OpenAsStream(handle);
98 Возвращает await stream.ReadAllBytesAsync(cancellationToken)
```

<a id="sym-14275"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 105 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 105–119

```
107 Если reader.Type.Guid == LeafChunkedDataNode.BlobTypeGuid
109   Возвращает options.GetConverter<LeafChunkedDataNode>().Read(reader, options)
111 Иначе
111   Если reader.Type.Guid == InteriorChunkedDataNode.BlobTypeGuid
113     Возвращает options.GetConverter<InteriorChunkedDataNode>().Read(reader, options)
116   Иначе
117     Выбрасывает исключение — throw new NotSupportedException();
```

<a id="sym-14276"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 122 · method

```
Write(IBlobWriter writer, ChunkedDataNode value, BlobSerializerOptions options)
```

AST · строки 122–136

```
124 Если value is LeafChunkedDataNode leafNode
126   Возвращает options.GetConverter<LeafChunkedDataNode>().Write(writer, leafNode, options)
128 Иначе
128   Если value is InteriorChunkedDataNode interiorNode
130     Возвращает options.GetConverter<InteriorChunkedDataNode>().Write(writer, interiorNode, options)
133   Иначе
134     Выбрасывает исключение — throw new NotSupportedException();
```

<a id="sym-14277"></a>

## ChunkedDataNodeRef

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 167 · method

```
ChunkedDataNodeRef(ChunkedDataNodeType Type, long Length, uint RollingHash, IHashedBlobRef<ChunkedDataNode> Inner)
```

AST · строки 167–290

```
182 Инициализирует — : this(ChunkedDataNodeType.Leaf, length, rollingHash, handle)
183 Пустое тело функции.
```

<a id="sym-14278"></a>

## LeafChunkedDataNodeRef

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 297 · method

```
LeafChunkedDataNodeRef(long Length, IHashedBlobRef<LeafChunkedDataNode> Inner)
```

Границы Ctags с фрагментами · строки 297–319

```
300 Объявляет — public BlobSerializerOptions? SerializerOptions => Inner.SerializerOptions;
303 Объявляет — public IBlobRef Innermost => Inner.Innermost;
306 Объявляет — public IoHash Hash => Inner.Hash;
309 Вложенное определение — public ValueTask FlushAsync(CancellationToken cancellationToken = default)
313 Вложенное определение — public ValueTask<BlobData> ReadBlobDataAsync(CancellationToken cancellationToken = default)
317 Вложенное определение — public bool TryGetLocator([NotNullWhen(true)] out BlobLocator locator)
```

<a id="sym-14279"></a>

## LeafChunkedData

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 326 · method

```
LeafChunkedData(IoHash Hash, List<ChunkedDataNodeRef> LeafHandles)
```

Комментарий исходника

```
<summary>
Stores the flat list of chunks produced from chunking a single data stream
</summary>
<param name="Hash">Hash of the data</param>
<param name="LeafHandles">Handles to the leaf chunks</param>
```

<a id="sym-14280"></a>

## LeafChunkedDataNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 347 · method

```
LeafChunkedDataNode(ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 347–350

```
349 Записывает в Data значение data
```

<a id="sym-14281"></a>

## CopyToStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 353 · method

```
CopyToStreamAsync(Stream outputStream, BlobSerializerOptions? options, CancellationToken cancellationToken)
```

AST · строки 353–356

```
355 Операция — await outputStream.WriteAsync(Data, cancellationToken)
```

<a id="sym-14282"></a>

## CopyToStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 364 · method

```
CopyToStreamAsync(BlobData nodeData, Stream outputStream, CancellationToken cancellationToken)
```

AST · строки 364–368

```
367 Операция — await outputStream.WriteAsync(nodeData.Data, cancellationToken)
```

<a id="sym-14283"></a>

## CreateFromFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 378 · method

```
CreateFromFileAsync(IBlobWriter writer, FileReference file, LeafChunkedDataNodeOptions options, CancellationToken cancellationToken)
```

AST · строки 378–384

```
380 Область использования — using (FileStream stream = FileReference.Open(file, FileMode.Open, FileAccess.Read, FileShare.Read))
382   Возвращает await CreateFromStreamAsync(writer, stream, options, null, cancellationToken)
```

<a id="sym-14284"></a>

## CreateFromFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 394 · method

```
CreateFromFileAsync(IBlobWriter writer, FileInfo file, LeafChunkedDataNodeOptions options, CancellationToken cancellationToken)
```

AST · строки 394–400

```
396 Область использования — using (FileStream stream = file.Open(FileMode.Open, FileAccess.Read, FileShare.Read))
398   Возвращает await CreateFromStreamAsync(writer, stream, options, null, cancellationToken)
```

<a id="sym-14285"></a>

## CreateFromStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 410 · method

```
CreateFromStreamAsync(IBlobWriter writer, Stream stream, LeafChunkedDataNodeOptions options, CancellationToken cancellationToken)
```

AST · строки 410–413

```
412 Возвращает CreateFromStreamAsync(writer, stream, options, null, cancellationToken)
```

<a id="sym-14286"></a>

## CreateFromStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 424 · method

```
CreateFromStreamAsync(IBlobWriter writer, Stream stream, LeafChunkedDataNodeOptions options, UpdateStats? updateStats, CancellationToken cancellationToken)
```

AST · строки 424–466

```
426 Объявляет — using Blake3.Hasher hasher = Blake3.Hasher.New();
427 Объявляет — using IMemoryOwner<byte> readBuffer = MemoryPool<byte>.Shared.Rent(options.MaxSize);
429 Объявляет — List<ChunkedDataNodeRef> leafNodeRefs = [];
431 Объявляет — int size = 0;
432 Объявляет — int sizeSinceProgressUpdate = 0;
433 Цикл — for (; ; )
435   Обновляет size операцией += с await stream.ReadGreedyAsync(readBuffer.Memory.Slice(size), cancellationToken)
436   Если size == 0 && leafNodeRefs.Count > 0
438     Выходит из ближайшего цикла или switch — break;
441   Объявляет — uint rollingHash;
442   Объявляет — int nextLength = GetChunkLength(readBuffer.Memory.Span.Slice(0, size), options, out rollingHash);
444   Объявляет — ReadOnlyMemory<byte> nextBlobData = readBuffer.Memory.Slice(0, nextLength);
445   Вызывает writer.WriteFixedLengthBytes(nextBlobData.Span)
446   Вызывает hasher.Update(nextBlobData.Span)
448   Обновляет sizeSinceProgressUpdate операцией += с nextLength
449   Если sizeSinceProgressUpdate > 512 * 1024
451     Вызывает updateStats?.Update(0, sizeSinceProgressUpdate)
452     Записывает в sizeSinceProgressUpdate значение 0
455   Объявляет — IHashedBlobRef<LeafChunkedDataNode> blobHandle = await writer.CompleteAsync<LeafChunkedDataNode>(LeafChunkedDataNodeConverter.BlobType, cancellationToken);
456   Вызывает leafNodeRefs.Add(new ChunkedDataNodeRef(nextLength, rollingHash, blobHandle))
458   Вызывает readBuffer.Memory.Slice(nextLength, size - nextLength).CopyTo(readBuffer.Memory)
459   Обновляет size операцией -= с nextLength
462 Вызывает updateStats?.Update(1, sizeSinceProgressUpdate)
464 Объявляет — IoHash hash = IoHash.FromBlake3(hasher);
465 Возвращает new LeafChunkedData(hash, leafNodeRefs)
```

<a id="sym-14287"></a>

## CreateFromChunkerOutputAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 468 · method

```
CreateFromChunkerOutputAsync(IBlobWriter writer, ChunkerOutput output, UpdateStats? updateStats, CancellationToken cancellationToken)
```

AST · строки 468–496

```
470 Объявляет — using Blake3.Hasher hasher = Blake3.Hasher.New();
472 Объявляет — List<ChunkedDataNodeRef> leafNodeRefs = [];
474 Объявляет — int sizeSinceProgressUpdate = 0;
475 Цикл с условием — while (await output.MoveNextAsync(cancellationToken))
477   Объявляет — ReadOnlyMemory<byte> data = output.Data;
478   Вызывает writer.WriteFixedLengthBytes(data.Span)
479   Вызывает hasher.Update(data.Span)
481   Обновляет sizeSinceProgressUpdate операцией += с data.Length
482   Если sizeSinceProgressUpdate > 512 * 1024
484     Вызывает updateStats?.Update(0, sizeSinceProgressUpdate)
485     Записывает в sizeSinceProgressUpdate значение 0
488   Объявляет — IHashedBlobRef<LeafChunkedDataNode> blobHandle = await writer.CompleteAsync<LeafChunkedDataNode>(LeafChunkedDataNodeConverter.BlobType, cancellationToken);
489   Вызывает leafNodeRefs.Add(new ChunkedDataNodeRef(data.Length, output.RollingHash, blobHandle))
492 Вызывает updateStats?.Update(1, sizeSinceProgressUpdate)
494 Объявляет — IoHash hash = IoHash.FromBlake3(hasher);
495 Возвращает new LeafChunkedData(hash, leafNodeRefs)
```

<a id="sym-14288"></a>

## GetChunkLength

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 505 · method

```
GetChunkLength(ReadOnlySpan<byte> inputData, LeafChunkedDataNodeOptions options, out uint rollingHash)
```

AST · строки 505–508

```
507 Возвращает BuzHash.FindChunkLength(inputData, options.MinSize, options.MaxSize, options.TargetSize, out rollingHash)
```

<a id="sym-14289"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 518 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 518–522

```
520 Объявляет — byte[] data = reader.GetMemory().ToArray();
521 Возвращает new LeafChunkedDataNode(data)
```

<a id="sym-14290"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 524 · method

```
Write(IBlobWriter writer, LeafChunkedDataNode value, BlobSerializerOptions options)
```

AST · строки 524–528

```
526 Вызывает writer.WriteFixedLengthBytes(value.Data.Span)
527 Возвращает BlobType
```

<a id="sym-14291"></a>

## InteriorChunkedDataNodeOptions

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 538 · method

```
InteriorChunkedDataNodeOptions(int MinChildCount, int TargetChildCount, int MaxChildCount, uint SliceThreshold)
```

AST · строки 538–552

```
549 Инициализирует — : this(minChildCount, targetChildCount, maxChildCount, (uint)((1UL << 32) / (uint)targetChildCount))
550 Пустое тело функции.
```

<a id="sym-14292"></a>

## InteriorChunkedDataNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 574 · method

```
InteriorChunkedDataNode(IReadOnlyList<ChunkedDataNodeRef> children)
```

Границы Ctags · строки 574–577

```
576 Записывает в Children значение children
```

<a id="sym-14293"></a>

## CreateTreeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 587 · method

```
CreateTreeAsync(LeafChunkedData leafChunkedData, InteriorChunkedDataNodeOptions options, IBlobWriter writer, CancellationToken cancellationToken)
```

AST · строки 587–591

```
589 Объявляет — ChunkedDataNodeRef rootRef = await CreateTreeAsync(leafChunkedData.LeafHandles, options, writer, cancellationToken);
590 Возвращает new ChunkedData(leafChunkedData.Hash, rootRef)
```

<a id="sym-14294"></a>

## CreateTreeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 601 · method

```
CreateTreeAsync(List<ChunkedDataNodeRef> nodeRefs, InteriorChunkedDataNodeOptions chunkingOptions, IBlobWriter writer, CancellationToken cancellationToken)
```

AST · строки 601–624

```
603 Объявляет — await using MemoryBlobWriter memoryWriter = new(writer.Options);
605 Объявляет — List<ChunkedDataNodeRef> handleBuffer = [];
607 Объявляет — List<(InteriorChunkedDataNode, long)> interiorNodes = [];
608 Цикл с условием — while (nodeRefs.Count > 1)
610   Вызывает interiorNodes.Clear()
611   Вызывает CreateTreeLayer(nodeRefs, chunkingOptions, interiorNodes)
613   Вызывает handleBuffer.Clear()
614   Перебор — foreach ((InteriorChunkedDataNode interiorNode, long interiorLength) in interiorNodes)
616     Объявляет — IHashedBlobRef<InteriorChunkedDataNode> interiorHandle = await memoryWriter.WriteBlobAsync(interiorNode, cancellationToken);
617     Вызывает handleBuffer.Add(new ChunkedDataNodeRef(interiorLength, interiorHandle))
620   Записывает в nodeRefs значение handleBuffer
623 Возвращает await OrderTreeAsync(nodeRefs[0], writer, cancellationToken)
```

<a id="sym-14295"></a>

## OrderTreeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 626 · method

```
OrderTreeAsync(ChunkedDataNodeRef source, IBlobWriter writer, CancellationToken cancellationToken)
```

AST · строки 626–645

```
628 Если source.Type != ChunkedDataNodeType.Interior
630   Возвращает source
633 Объявляет — InteriorChunkedDataNode sourceNode = await source.ReadBlobAsync<InteriorChunkedDataNode>(cancellationToken: cancellationToken);
635 Объявляет — List<ChunkedDataNodeRef> children = [.. sourceNode.Children];
636 Цикл — for (int idx = children.Count - 1; idx >= 0; idx--)
638   Записывает в children[idx] значение await OrderTreeAsync(children[idx], writer, cancellationToken)
641 Объявляет — InteriorChunkedDataNode targetNode = new(children);
642 Объявляет — IHashedBlobRef<InteriorChunkedDataNode> targetHandle = await writer.WriteBlobAsync(targetNode, cancellationToken);
644 Возвращает new ChunkedDataNodeRef(source.Length, targetHandle)
```

<a id="sym-14296"></a>

## CreateTreeLayer

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 650 · method

```
CreateTreeLayer(List<ChunkedDataNodeRef> nodeRefs, InteriorChunkedDataNodeOptions options, List<(InteriorChunkedDataNode, long)> interiorNodes)
```

AST · строки 650–680

```
652 Объявляет — Span<byte> buffer = stackalloc byte[IoHash.NumBytes];
654 Цикл — for (int index = 0; index < nodeRefs.Count;)
656   Объявляет — int minIndex = index;
657   Объявляет — int maxIndex = Math.Min(minIndex + options.MaxChildCount, nodeRefs.Count);
659   Записывает в index значение Math.Min(index + options.MinChildCount, nodeRefs.Count)
660   Цикл — for (; index < maxIndex; index++)
662     Вызывает nodeRefs[index].Hash.CopyTo(buffer)
664     Объявляет — uint value = BinaryPrimitives.ReadUInt32LittleEndian(buffer);
665     Если value < options.SliceThreshold
667       Выходит из ближайшего цикла или switch — break;
671   Объявляет — ChunkedDataNodeRef[] children = new ChunkedDataNodeRef[index - minIndex];
672   Цикл — for (int childIndex = minIndex; childIndex < index; childIndex++)
674     Записывает в children[childIndex - minIndex] значение nodeRefs[childIndex]
677   Объявляет — long interiorLength = children.Sum(x => x.Length);
678   Вызывает interiorNodes.Add((new InteriorChunkedDataNode(children), interiorLength))
```

<a id="sym-14297"></a>

## CopyToStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 683 · method

```
CopyToStreamAsync(Stream outputStream, BlobSerializerOptions? options, CancellationToken cancellationToken)
```

AST · строки 683–690

```
685 Перебор — foreach (ChunkedDataNodeRef childNodeRef in Children)
687   Объявляет — ChunkedDataNode childNode = await childNodeRef.ReadBlobAsync(options, cancellationToken);
688   Операция — await childNode.CopyToStreamAsync(outputStream, options, cancellationToken)
```

<a id="sym-14298"></a>

## CopyToStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 698 · method

```
CopyToStreamAsync(BlobData nodeData, Stream outputStream, CancellationToken cancellationToken)
```

AST · строки 698–721

```
700 Объявляет — BlobReader nodeReader = new(nodeData, null);
701 Цикл с условием — while (nodeReader.GetMemory(0).Length > 0)
703   Объявляет — IHashedBlobRef<ChunkedDataNode> handle = nodeReader.ReadBlobRef<ChunkedDataNode>();
705   Объявляет — ChunkedDataNodeType type = ChunkedDataNodeType.Unknown;
706   Если nodeReader.Version >= 2
708     Записывает в type значение (ChunkedDataNodeType)nodeReader.ReadUnsignedVarInt()
710   Если nodeReader.Version >= 3
712     Записывает в _ значение nodeReader.ReadUnsignedVarInt()
714   Если nodeReader.Version >= (int)HordeApiVersion.AddRollingHashesForLeafNodes && type == ChunkedDataNodeType.Leaf
716     Записывает в _ значение nodeReader.ReadUInt32()
719   Операция — await handle.CopyToStreamAsync(outputStream, cancellationToken)
```

<a id="sym-14299"></a>

## InteriorChunkedDataNodeConverter

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 734 · method

```
InteriorChunkedDataNodeConverter()
```

Границы Ctags · строки 734–736

```
735 Пустое тело функции.
```

<a id="sym-14300"></a>

## InteriorChunkedDataNodeConverter

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 742 · method

```
InteriorChunkedDataNodeConverter(HordeApiVersion writeVersion)
```

Границы Ctags · строки 742–745

```
744 Записывает в _writeVersion значение writeVersion
```

<a id="sym-14301"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 748 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 748–777

```
751 Объявляет — List<ChunkedDataNodeRef> children = [];
752 Цикл с условием — while (reader.GetMemory().Length > 0)
754   Объявляет — IHashedBlobRef<ChunkedDataNode> handle = reader.ReadBlobRef<ChunkedDataNode>();
756   Объявляет — ChunkedDataNodeType type = ChunkedDataNodeType.Unknown;
757   Если reader.Version >= 2
759     Записывает в type значение (ChunkedDataNodeType)reader.ReadUnsignedVarInt()
762   Объявляет — long length = -1;
763   Если reader.Version >= 3
765     Записывает в length значение (long)reader.ReadUnsignedVarInt()
768   Объявляет — uint rollingHash = 0;
769   Если reader.Version >= (int)HordeApiVersion.AddRollingHashesForLeafNodes && type == ChunkedDataNodeType.Leaf
771     Записывает в rollingHash значение reader.ReadUInt32()
774   Вызывает children.Add(new ChunkedDataNodeRef(type, length, rollingHash, handle))
776 Возвращает new InteriorChunkedDataNode(children)
```

<a id="sym-14302"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 780 · method

```
Write(IBlobWriter writer, InteriorChunkedDataNode value, BlobSerializerOptions options)
```

AST · строки 780–797

```
782 Перебор — foreach (ChunkedDataNodeRef child in value.Children)
784   Вызывает writer.WriteBlobRef(child)
785   Вызывает writer.WriteUnsignedVarInt((int)child.Type)
787   Если _writeVersion >= HordeApiVersion.AddLengthsToInteriorNodes
789     Вызывает writer.WriteUnsignedVarInt((ulong)child.Length)
791   Если _writeVersion >= HordeApiVersion.AddRollingHashesForLeafNodes && child.Type == ChunkedDataNodeType.Leaf
793     Вызывает writer.WriteUInt32(child.RollingHash)
796 Возвращает GetBlobType(_writeVersion)
```

<a id="sym-14303"></a>

## GetBlobType

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 802 · method

```
GetBlobType(HordeApiVersion version)
```

AST · строки 802–818

```
804 Объявляет — int blobVersion;
805 Если version >= HordeApiVersion.AddRollingHashesForLeafNodes
807   Записывает в blobVersion значение (int)HordeApiVersion.AddRollingHashesForLeafNodes
809 Иначе
809   Если version >= HordeApiVersion.AddLengthsToInteriorNodes
811     Записывает в blobVersion значение 3
814   Иначе
815     Записывает в blobVersion значение 2
817 Возвращает new BlobType(InteriorChunkedDataNode.BlobTypeGuid, blobVersion)
```

<a id="sym-14304"></a>

## ChunkedDataStream

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 850 · method

```
ChunkedDataStream(ChunkedDataNodeRef chunkedDataNodeRef)
```

Границы Ctags · строки 850–852

```
852 Пустое тело функции.
```

<a id="sym-14305"></a>

## ChunkedDataStream

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 859 · method

```
ChunkedDataStream(IBlobRef<ChunkedDataNode> entry, long? length)
```

Границы Ctags · строки 859–865

```
861 Записывает в _pipe значение new Pipe()
862 Записывает в _readStream значение _pipe.Reader.AsStream()
863 Записывает в _writeTask значение BackgroundTask.StartNew(ctx => WriteDataAsync(entry, _pipe.Writer, ctx))
864 Записывает в _length значение length
```

<a id="sym-14306"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 868 · method

```
DisposeAsync()
```

AST · строки 868–875

```
870 Операция — await base.DisposeAsync()
872 Операция — await _writeTask.DisposeAsync()
874 Вызывает _readStream.Dispose()
```

<a id="sym-14307"></a>

## WriteDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 877 · method

```
WriteDataAsync(IBlobRef<ChunkedDataNode> entry, PipeWriter pipeWriter, CancellationToken cancellationToken)
```

AST · строки 877–881

```
879 Объявляет — using Stream stream = pipeWriter.AsStream();
880 Операция — await entry.CopyToStreamAsync(stream, cancellationToken)
```

<a id="sym-14308"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 884 · method

```
ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 884–884

```
884 Результат выражения — _readStream.ReadAsync(buffer, cancellationToken)
```

<a id="sym-14309"></a>

## Flush

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 887 · method

```
Flush()
```

AST · строки 887–889

```
888 Пустое тело функции.
```

<a id="sym-14310"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 892 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 892–892

```
892 Результат выражения — _readStream.Read(buffer, offset, count)
```

<a id="sym-14311"></a>

## Seek

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 895 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 895–895

```
895 Результат выражения — throw new NotSupportedException()
```

<a id="sym-14312"></a>

## SetLength

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 898 · method

```
SetLength(long value)
```

AST · строки 898–898

```
898 Результат выражения — throw new NotSupportedException()
```

<a id="sym-14313"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataNode.cs, строка 901 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 901–901

```
901 Результат выражения — throw new NotSupportedException()
```

<a id="sym-14314"></a>

## ChunkingOptions

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 31 · method

```
ChunkingOptions()
```

Границы Ctags · строки 31–35

```
33 Записывает в LeafOptions значение LeafChunkedDataNodeOptions.Default
34 Записывает в InteriorOptions значение InteriorChunkedDataNodeOptions.Default
```

<a id="sym-14315"></a>

## LeafChunkedDataNodeOptions

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 44 · method

```
LeafChunkedDataNodeOptions(int MinSize, int MaxSize, int TargetSize)
```

AST · строки 44–69

```
66 Инициализирует — : this(size, size, size)
67 Пустое тело функции.
```

<a id="sym-14316"></a>

## LeafChunkedDataWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 101 · method

```
LeafChunkedDataWriter(IBlobWriter leafNodeWriter)
```

Границы Ctags · строки 101–104

```
103 Пустое тело функции.
```

<a id="sym-14317"></a>

## LeafChunkedDataWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 111 · method

```
LeafChunkedDataWriter(IBlobWriter leafNodeWriter, LeafChunkedDataNodeOptions leafChunkOptions)
```

Границы Ctags · строки 111–116

```
113 Записывает в _writer значение leafNodeWriter
114 Записывает в _leafChunkOptions значение leafChunkOptions
115 Записывает в _hasher значение Blake3.Hasher.New()
```

<a id="sym-14318"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 119 · method

```
Dispose()
```

AST · строки 119–122

```
121 Вызывает _hasher.Dispose()
```

<a id="sym-14319"></a>

## Reset

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 127 · method

```
Reset()
```

AST · строки 127–133

```
129 Вызывает _leafHandles.Clear()
130 Вызывает ResetLeafState()
131 Записывает в _totalLength значение 0
132 Вызывает _hasher.Reset()
```

<a id="sym-14320"></a>

## ResetLeafState

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 138 · method

```
ResetLeafState()
```

AST · строки 138–141

```
140 Записывает в _leafHash значение 0
```

<a id="sym-14321"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 148 · method

```
CreateAsync(FileInfo fileInfo, CancellationToken cancellationToken)
```

AST · строки 148–151

```
150 Возвращает await CreateAsync(fileInfo, DefaultBufferLength, cancellationToken)
```

<a id="sym-14322"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 159 · method

```
CreateAsync(FileInfo fileInfo, int bufferLength, CancellationToken cancellationToken)
```

AST · строки 159–165

```
161 Область использования — using (FileStream stream = fileInfo.OpenRead())
163   Возвращает await CreateAsync(stream, bufferLength, cancellationToken)
```

<a id="sym-14323"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 172 · method

```
CreateAsync(Stream stream, CancellationToken cancellationToken)
```

AST · строки 172–175

```
174 Возвращает await CreateAsync(stream, DefaultBufferLength, cancellationToken)
```

<a id="sym-14324"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 183 · method

```
CreateAsync(Stream stream, int bufferLength, CancellationToken cancellationToken)
```

AST · строки 183–188

```
185 Вызывает Reset()
186 Операция — await AppendAsync(stream, bufferLength, cancellationToken)
187 Возвращает await CompleteAsync(cancellationToken)
```

<a id="sym-14325"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 195 · method

```
CreateAsync(ReadOnlyMemory<byte> data, CancellationToken cancellationToken)
```

AST · строки 195–200

```
197 Вызывает Reset()
198 Операция — await AppendAsync(data, cancellationToken)
199 Возвращает await CompleteAsync(cancellationToken)
```

<a id="sym-14326"></a>

## AppendAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 207 · method

```
AppendAsync(Stream stream, CancellationToken cancellationToken)
```

AST · строки 207–210

```
209 Операция — await AppendAsync(stream, DefaultBufferLength, cancellationToken)
```

<a id="sym-14327"></a>

## AppendAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 218 · method

```
AppendAsync(Stream stream, int bufferLength, CancellationToken cancellationToken)
```

AST · строки 218–221

```
220 Операция — await stream.ReadAllBytesAsync(bufferLength, async (x) => await AppendAsync(x, cancellationToken), cancellationToken)
```

<a id="sym-14328"></a>

## AppendAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 228 · method

```
AppendAsync(ReadOnlyMemory<byte> data, CancellationToken cancellationToken)
```

AST · строки 228–248

```
230 Вызывает _hasher.Update(data.Span)
232 Цикл — for (; ; )
234   Объявляет — int appendLength = AppendToLeafNode(_writer.WrittenMemory.Span, data.Span, ref _leafHash, _leafChunkOptions);
235   Вызывает _writer.WriteFixedLengthBytes(data.Slice(0, appendLength).Span)
237   Записывает в data значение data.Slice(appendLength)
239   Обновляет _totalLength операцией += с appendLength
241   Если data.Length == 0
243     Выходит из ближайшего цикла или switch — break;
246   Операция — await FlushLeafNodeAsync(cancellationToken)
```

<a id="sym-14329"></a>

## AppendToLeafNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 258 · method

```
AppendToLeafNode(ReadOnlySpan<byte> currentData, ReadOnlySpan<byte> appendData, ref uint rollingHash, LeafChunkedDataNodeOptions options)
```

AST · строки 258–325

```
261 Если options.MinSize == options.TargetSize && options.MaxSize == options.TargetSize
263   Возвращает Math.Min(appendData.Length, options.MaxSize - (int)currentData.Length)
267 Объявляет — int maxAppendLength = options.MaxSize - currentData.Length;
268 Если maxAppendLength < appendData.Length
270   Записывает в appendData значение appendData.Slice(0, maxAppendLength)
274 Объявляет — int appendLength = 0;
277 Объявляет — int windowSize = options.MinSize;
278 Если currentData.Length < windowSize
280   Записывает в appendLength значение Math.Min(windowSize - (int)currentData.Length, appendData.Length)
281   Записывает в rollingHash значение BuzHash.Add(rollingHash, appendData.Slice(0, appendLength))
285 Объявляет — uint rollingHashThreshold = (uint)((1L << 32) / (options.TargetSize - options.MinSize));
288 Если appendLength < appendData.Length && windowSize > appendLength
290   Объявляет — int overlap = windowSize - appendLength;
291   Объявляет — int overlapLength = Math.Min(appendData.Length - appendLength, overlap);
293   Объявляет — ReadOnlySpan<byte> tailSpan = currentData.Slice(currentData.Length - overlap, overlapLength);
294   Объявляет — ReadOnlySpan<byte> headSpan = appendData.Slice(appendLength, overlapLength);
296   Объявляет — int count = BuzHash.Update(tailSpan, headSpan, windowSize, rollingHashThreshold, ref rollingHash);
297   Если count != -1
299     Обновляет appendLength операцией += с count
300     Возвращает appendLength
303   Обновляет appendLength операцией += с headSpan.Length
307 Если appendLength < appendData.Length
309   Вызывает Debug.Assert(appendLength >= windowSize)
311   Объявляет — ReadOnlySpan<byte> tailSpan = appendData.Slice(appendLength - windowSize, appendData.Length - windowSize);
312   Объявляет — ReadOnlySpan<byte> headSpan = appendData.Slice(appendLength);
314   Объявляет — int count = BuzHash.Update(tailSpan, headSpan, windowSize, rollingHashThreshold, ref rollingHash);
315   Если count != -1
317     Обновляет appendLength операцией += с count
318     Возвращает appendLength
321   Обновляет appendLength операцией += с headSpan.Length
324 Возвращает appendLength
```

<a id="sym-14330"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 332 · method

```
CompleteAsync(CancellationToken cancellationToken)
```

AST · строки 332–343

```
334 Объявляет — IoHash hash = IoHash.FromBlake3(_hasher);
335 Операция — await FlushLeafNodeAsync(cancellationToken)
336 Объявляет — LeafChunkedData leafChunkedData = new(hash, [.. _leafHandles]);
338 Вызывает _leafHandles.Clear()
339 Вызывает _hasher.Reset()
340 Записывает в _totalLength значение 0
342 Возвращает leafChunkedData
```

<a id="sym-14331"></a>

## FlushLeafNodeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 350 · method

```
FlushLeafNodeAsync(CancellationToken cancellationToken)
```

AST · строки 350–356

```
352 Объявляет — int leafLength = _writer.WrittenMemory.Length;
353 Объявляет — IHashedBlobRef<LeafChunkedDataNode> leafHandle = await _writer.CompleteAsync<LeafChunkedDataNode>(LeafChunkedDataNodeConverter.BlobType, cancellationToken);
354 Вызывает _leafHandles.Add(new ChunkedDataNodeRef(leafLength, _leafHash, leafHandle))
355 Вызывает ResetLeafState()
```

<a id="sym-14332"></a>

## ChunkedData

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 364 · method

```
ChunkedData(IoHash StreamHash, ChunkedDataNodeRef Root)
```

Границы Ctags · строки 364–390

```
366 Объявляет — static readonly ChunkingOptions s_defaultChunkingOptions = new();
374 Вложенное определение — public static Task<ChunkedData> CreateAsync(IBlobWriter blobWriter, ReadOnlyMemory<byte> data, CancellationToken cancellationToken = default)
384 Вложенное определение — public static async Task<ChunkedData> CreateAsync(IBlobWriter blobWriter, ReadOnlyMemory<byte> data, ChunkingOptions chunkingOptions, CancellationToken cancellationToken = default)
```

<a id="sym-14333"></a>

## ChunkedDataWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 409 · method

```
ChunkedDataWriter(IBlobWriter writer, ChunkingOptions chunkingOptions)
```

Границы Ctags · строки 409–414

```
411 Записывает в _writer значение writer
412 Записывает в _chunkingOptions значение chunkingOptions
413 Записывает в _leafWriter значение new LeafChunkedDataWriter(writer, chunkingOptions.LeafOptions)
```

<a id="sym-14334"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 417 · method

```
Dispose()
```

AST · строки 417–420

```
419 Вызывает _leafWriter.Dispose()
```

<a id="sym-14335"></a>

## Reset

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 425 · method

```
Reset()
```

AST · строки 425–428

```
427 Вызывает _leafWriter.Reset()
```

<a id="sym-14336"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 435 · method

```
CreateAsync(FileInfo fileInfo, CancellationToken cancellationToken)
```

AST · строки 435–440

```
437 Вызывает Reset()
438 Объявляет — LeafChunkedData leafChunkedData = await _leafWriter.CreateAsync(fileInfo, cancellationToken);
439 Возвращает await InteriorChunkedDataNode.CreateTreeAsync(leafChunkedData, _chunkingOptions.InteriorOptions, _writer, cancellationToken)
```

<a id="sym-14337"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 447 · method

```
CreateAsync(ReadOnlyMemory<byte> data, CancellationToken cancellationToken)
```

AST · строки 447–452

```
449 Вызывает Reset()
450 Операция — await _leafWriter.AppendAsync(data, cancellationToken)
451 Возвращает await CompleteAsync(cancellationToken)
```

<a id="sym-14338"></a>

## AppendAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 459 · method

```
AppendAsync(ReadOnlyMemory<byte> data, CancellationToken cancellationToken = default)
```

AST · строки 459–462

```
461 Операция — await _leafWriter.AppendAsync(data, cancellationToken)
```

<a id="sym-14339"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 469 · method

```
CompleteAsync(CancellationToken cancellationToken = default)
```

AST · строки 469–473

```
471 Объявляет — LeafChunkedData leafChunkedData = await _leafWriter.CompleteAsync(cancellationToken);
472 Возвращает await InteriorChunkedDataNode.CreateTreeAsync(leafChunkedData, _chunkingOptions.InteriorOptions, _writer, cancellationToken)
```

<a id="sym-14340"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/ChunkedDataWriter.cs, строка 480 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 480–485

```
482 Объявляет — ChunkedData chunkedData = await CompleteAsync(cancellationToken);
483 Операция — await _writer.FlushAsync(cancellationToken)
484 Возвращает chunkedData
```

<a id="sym-14341"></a>

## CommitNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/CommitNode.cs, строка 73 · method

```
CommitNode(int number, IHashedBlobRef<CommitNode>? parent, string author, string? authorId, string? committer, string? commiterId, string message, DateTime time, DirectoryNodeRef contents, Dictionary<Guid, IHashedBlobRef> metadata)
```

Границы Ctags · строки 73–85

```
75 Записывает в Number значение number
76 Записывает в Parent значение parent
77 Записывает в Author значение author
78 Записывает в AuthorId значение authorId
79 Записывает в Committer значение committer
80 Записывает в CommitterId значение commiterId
81 Записывает в Message значение message
82 Записывает в Time значение time
83 Записывает в Contents значение contents
84 Записывает в Metadata значение metadata
```

<a id="sym-14342"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/CommitNode.cs, строка 92 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 92–120

```
94 Объявляет — int number = (int)reader.ReadUnsignedVarInt();
96 Объявляет — IHashedBlobRef<CommitNode>? parent;
97 Если reader.ReadBoolean()
99   Записывает в parent значение reader.ReadBlobRef<CommitNode>()
102 Иначе
103   Записывает в parent значение null
106 Объявляет — string author = reader.ReadString();
107 Объявляет — string? authorId = reader.ReadOptionalString();
108 Объявляет — string? committer = reader.ReadOptionalString();
109 Объявляет — string? committerId = reader.ReadOptionalString();
110 Объявляет — string message = reader.ReadString();
111 Объявляет — DateTime time = reader.ReadDateTime();
113 Объявляет — IHashedBlobRef<DirectoryNode> contentsNode = reader.ReadBlobRef<DirectoryNode>();
114 Объявляет — long length = (long)reader.ReadUnsignedVarInt();
115 Объявляет — DirectoryNodeRef contents = new(length, contentsNode);
117 Объявляет — Dictionary<Guid, IHashedBlobRef> metadata = reader.ReadDictionary(() => reader.ReadGuidUnrealOrder(), () => reader.ReadBlobRef());
119 Возвращает new CommitNode(number, parent, author, authorId, committer, committerId, message, time, contents, metadata)
```

<a id="sym-14343"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/CommitNode.cs, строка 123 · method

```
Write(IBlobWriter writer, CommitNode value, BlobSerializerOptions options)
```

AST · строки 123–144

```
125 Вызывает writer.WriteUnsignedVarInt(value.Number)
126 Вызывает writer.WriteBoolean(value.Parent != null)
127 Если value.Parent != null
129   Вызывает writer.WriteBlobRef(value.Parent)
131 Вызывает writer.WriteString(value.Author)
132 Вызывает writer.WriteOptionalString(value.AuthorId)
133 Вызывает writer.WriteOptionalString(value.Committer)
134 Вызывает writer.WriteOptionalString(value.CommitterId)
135 Вызывает writer.WriteString(value.Message)
136 Вызывает writer.WriteDateTime(value.Time)
138 Вызывает writer.WriteBlobRef(value.Contents.Handle)
139 Вызывает writer.WriteUnsignedVarInt((ulong)value.Contents.Length)
141 Вызывает writer.WriteDictionary(value.Metadata, key => writer.WriteGuidUnrealOrder(key), value => writer.WriteBlobRef(value))
143 Возвращает s_blobType
```

<a id="sym-14344"></a>

## DdcRefNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DdcRefNode.cs, строка 33 · method

```
DdcRefNode(IoHash rootHash)
```

Границы Ctags · строки 33–37

```
35 Записывает в RootHash значение rootHash
36 Записывает в References значение []
```

<a id="sym-14345"></a>

## DdcRefNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DdcRefNode.cs, строка 42 · method

```
DdcRefNode(IoHash rootHash, IEnumerable<IHashedBlobRef> references)
```

Границы Ctags · строки 42–46

```
44 Записывает в RootHash значение rootHash
45 Записывает в References значение [.. references]
```

<a id="sym-14346"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DdcRefNode.cs, строка 53 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 53–58

```
55 Объявляет — IoHash rootHash = reader.ReadIoHash();
56 Объявляет — List<IHashedBlobRef> references = reader.ReadList(x => reader.ReadBlobRef());
57 Возвращает new DdcRefNode(rootHash, references)
```

<a id="sym-14347"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DdcRefNode.cs, строка 60 · method

```
Write(IBlobWriter writer, DdcRefNode value, BlobSerializerOptions options)
```

AST · строки 60–65

```
62 Вызывает writer.WriteIoHash(value.RootHash)
63 Вызывает writer.WriteList(value.References, x => writer.WriteBlobRef(x))
64 Возвращает s_blobType
```

<a id="sym-14348"></a>

## ExtractStatsLogger

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 69 · method

```
ExtractStatsLogger(int totalCount, long totalSize, ILogger logger)
```

Границы Ctags · строки 69–74

```
71 Записывает в _totalCount значение totalCount
72 Записывает в _totalSize значение totalSize
73 Записывает в _logger значение logger
```

<a id="sym-14349"></a>

## Report

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 77 · method

```
Report(IExtractStats stats)
```

AST · строки 77–101

```
79 Если ShowDownloadStats
81   Объявляет — double downloadRate = (stats.DownloadRate * 8.0) / (1024.0 * 1024.0);
82   Вызывает _logger.LogInformation("Downloaded {TotalSize:n1}mb, {Rate:n0} mbps", stats.DownloadSize / (1024.0 * 1024.0), downloadRate)
85 Если _totalCount > 0 && _totalSize > 0
87   Вызывает _logger.LogInformation("Written {NumFiles:n0}/{TotalFiles:n0} files ({Size:n1}/{TotalSize:n1}mb, {Rate:n1}mb/s, {Pct}%)", stats.NumFiles, _totalCount, stats.ExtractSize / (1024.0 * 1024.0), _totalSize / (1024.0 * 1024.0), stats.ExtractRate / (1024.0 * 1024.0), (int)((Math.Max(stats.ExtractSize, 1) * 100) / Math.Max(_totalSize, 1)))
89 Иначе
89   Если _totalCount > 0
91     Вызывает _logger.LogInformation("Written {NumFiles:n0}/{TotalFiles:n0} files ({Size:n1}mb, {Rate:n1}mb/s)", stats.NumFiles, _totalCount, stats.ExtractSize / (1024.0 * 1024.0), stats.ExtractRate / (1024.0 * 1024.0))
93   Иначе
93     Если _totalSize > 0
95       Вызывает _logger.LogInformation("Written {NumFiles:n0} files ({Size:n1}/{TotalSize:n1}mb, {Rate:n1}mb/s, {Pct}%)", stats.NumFiles, stats.ExtractSize / (1024.0 * 1024.0), _totalSize / (1024.0 * 1024.0), stats.ExtractRate / (1024.0 * 1024.0), (int)((Math.Max(stats.ExtractSize, 1) * 100) / Math.Max(_totalSize, 1)))
98     Иначе
99       Вызывает _logger.LogInformation("Written {NumFiles:n0} files ({Size:n1}mb, {Rate:n1}mb/s)", stats.NumFiles, stats.ExtractSize / (1024.0 * 1024.0), stats.ExtractRate / (1024.0 * 1024.0))
```

<a id="sym-14350"></a>

## DefaultNumWriteTasks

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 137 · method

```
DefaultNumWriteTasks(long downloadSize)
```

AST · строки 137–138

```
138 Результат выражения — Math.Min(1 + (int)(downloadSize / (16 * 1024 * 1024)), 16)
```

<a id="sym-14351"></a>

## TraceBlobRead

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 172 · method

```
TraceBlobRead(string type, string path, IBlobRef handle, ILogger logger)
```

AST · строки 172–175

```
173 Пустое тело функции.
```

<a id="sym-14352"></a>

## ExtractAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 186 · method

```
ExtractAsync(this IBlobRef<DirectoryNode> directoryRef, DirectoryInfo directoryInfo, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 186–187

```
187 Результат выражения — ExtractAsync(directoryRef, directoryInfo, new ExtractOptions(), logger, cancellationToken)
```

<a id="sym-14353"></a>

## ExtractAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 198 · method

```
ExtractAsync(this IBlobRef<DirectoryNode> directoryRef, DirectoryInfo directoryInfo, IProgress<IExtractStats>? progress, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 198–201

```
200 Возвращает ExtractAsync(directoryRef, directoryInfo, new ExtractOptions { Progress = progress }, logger, cancellationToken)
```

<a id="sym-14354"></a>

## ExtractAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 213 · method

```
ExtractAsync(this IBlobRef<DirectoryNode> directoryRef, DirectoryInfo directoryInfo, IProgress<IExtractStats>? progress, TimeSpan frequency, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 213–217

```
215 Объявляет — DirectoryNode directoryNode = await directoryRef.ReadBlobAsync(cancellationToken);
216 Операция — await ExtractAsync(directoryNode, directoryInfo, new ExtractOptions { Progress = progress, ProgressUpdateFrequency = frequency }, logger, cancellationToken)
```

<a id="sym-14355"></a>

## ExtractAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 226 · method

```
ExtractAsync(this DirectoryNode directoryNode, DirectoryInfo directoryInfo, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 226–227

```
227 Результат выражения — ExtractAsync(directoryNode, directoryInfo, new ExtractOptions(), logger, cancellationToken)
```

<a id="sym-14356"></a>

## ExtractAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 237 · method

```
ExtractAsync(this IBlobRef<DirectoryNode> directoryRef, DirectoryInfo directoryInfo, ExtractOptions? options, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 237–241

```
239 Объявляет — DirectoryNode directoryNode = await directoryRef.ReadBlobAsync(cancellationToken);
240 Операция — await ExtractAsync(directoryNode, directoryInfo, options, logger, cancellationToken)
```

<a id="sym-14357"></a>

## ExtractAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 251 · method

```
ExtractAsync(this DirectoryNode directoryNode, DirectoryInfo directoryInfo, ExtractOptions? options, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 251–288

```
253 Обновляет options операцией ??= с new ExtractOptions()
255 Объявляет — int numReadTasks = options.NumReadTasks ?? ExtractOptions.DefaultNumReadTasks;
256 Объявляет — int numDecodeTasks = options.NumDecodeTasks ?? ExtractOptions.DefaultNumDecodeTasks;
257 Объявляет — int numWriteTasks = options.NumWriteTasks ?? Math.Min(1 + (int)(directoryNode.Length / (16 * 1024 * 1024)), 16);
258 Объявляет — int maxBatchSize = options.MaxBatchSize ?? BatchChunkReader.DefaultMaxBatchSize;
260 Область использования — await using (AsyncPipeline pipeline = new(cancellationToken))
262   Объявляет — using BatchOutputWriter outputWriter = new(logger);
263   Записывает в outputWriter.VerifyOutput значение options.VerifyOutput
264   Записывает в outputWriter.VerboseOutput значение options.VerboseOutput
266   Объявляет — using BatchChunkReader chunkReader = new(outputWriter.RequestWriter) { MaxBatchSize = maxBatchSize };
267   Записывает в chunkReader.VerifyHashes значение options.VerifyOutput
269   Вызывает logger.LogDebug("Using {NumReadTasks} read tasks, {NumDecodeTasks} decode tasks, {NumWriteTasks} write tasks, {MaxBatchSize} max batch size", numReadTasks, numDecodeTasks, numWriteTasks, chunkReader.MaxBatchSize)
271   Объявляет — Channel<ChunkReadRequest> blobRequests = Channel.CreateBounded<ChunkReadRequest>(new BoundedChannelOptions(chunkReader.MinQueueLength * 2));
272   Записывает в _ значение pipeline.AddTask(ctx => FindOutputChunksRootAsync(directoryInfo, directoryNode, blobRequests.Writer, options, logger, ctx))
274   Объявляет — Task[] readTasks = chunkReader.AddToPipeline(pipeline, numReadTasks, numDecodeTasks, blobRequests.Reader);
275   Записывает в _ значение Task.WhenAll(readTasks).ContinueWith(_ => outputWriter.RequestWriter.TryComplete(), TaskScheduler.Default)
277   Объявляет — Task[] writeTasks = outputWriter.AddToPipeline(pipeline, numWriteTasks);
279   Если options.Progress != null
281     Записывает в _ значение pipeline.AddTask(ctx => UpdateStatsAsync(chunkReader, outputWriter, Task.WhenAll(writeTasks), options.Progress, options.ProgressUpdateFrequency, ctx))
284   Операция — await pipeline.WaitForCompletionAsync()
286   Вызывает cancellationToken.ThrowIfCancellationRequested()
```

<a id="sym-14358"></a>

## FindOutputChunksRootAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 292 · method

```
FindOutputChunksRootAsync(DirectoryInfo rootDir, DirectoryNode node, ChannelWriter<ChunkReadRequest> writer, ExtractOptions options, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 292–296

```
294 Операция — await FindOutputChunksForDirectoryAsync(rootDir, "", node, writer, options, logger, cancellationToken)
295 Вызывает writer.Complete()
```

<a id="sym-14359"></a>

## FindOutputChunksForDirectoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 298 · method

```
FindOutputChunksForDirectoryAsync(DirectoryInfo rootDir, string path, DirectoryNode node, ChannelWriter<ChunkReadRequest> writer, ExtractOptions options, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 298–329

```
302 Объявляет — DirectoryReference rootDirRef = new(rootDir);
304 Перебор — foreach (FileEntry fileEntry in node.Files)
306   Объявляет — string filePath = CombinePaths(path, fileEntry.Name);
307   Объявляет — FileInfo fileInfo = new(Path.Combine(rootDir.FullName, filePath));
308   Если !new FileReference(fileInfo).IsUnderDirectory(rootDirRef)
310     Выбрасывает исключение — throw new InvalidDataException($"Directory node entry '{filePath}' would write outside the target directory");
312   Объявляет — OutputFile outputFile = new(filePath, fileInfo, fileEntry);
314   Операция — await FindOutputChunksForFileAsync(outputFile, writer, options, logger, cancellationToken)
317 Перебор — foreach (DirectoryEntry directoryEntry in node.Directories)
319   Объявляет — string subPath = CombinePaths(path, directoryEntry.Name);
320   Если !new DirectoryReference(Path.Combine(rootDir.FullName, subPath)).IsUnderDirectory(rootDirRef)
322     Выбрасывает исключение — throw new InvalidDataException($"Directory node entry '{subPath}' would write outside the target directory");
324   Вызывает TraceBlobRead("Directory", subPath, directoryEntry.Handle, logger)
325   Объявляет — DirectoryNode subDirectoryNode = await directoryEntry.Handle.ReadBlobAsync(cancellationToken);
327   Операция — await FindOutputChunksForDirectoryAsync(rootDir, subPath, subDirectoryNode, writer, options, logger, cancellationToken)
```

<a id="sym-14360"></a>

## FindOutputChunksForFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 331 · method

```
FindOutputChunksForFileAsync(OutputFile outputFile, ChannelWriter<ChunkReadRequest> writer, ExtractOptions options, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 331–359

```
333 Объявляет — long offset = 0;
334 Объявляет — ChunkReadRequest? bufferedRequest = null;
336 Перебор — await foreach (LeafChunkedDataNodeRef leafNodeRef in outputFile.FileEntry.Target.EnumerateLeafNodesAsync(cancellationToken))
338   Если options.VerboseOutput
340     Вызывает logger.LogInformation("Queuing {Path},{Offset} ({Locator})", outputFile.Path, offset, leafNodeRef.GetLocator())
343   Вызывает outputFile.IncrementRemaining()
344   Объявляет — ChunkReadRequest request = new(outputFile, offset, leafNodeRef);
345   Обновляет offset операцией += с leafNodeRef.Length
347   Если bufferedRequest != null
349     Операция — await writer.WriteAsync(bufferedRequest, cancellationToken)
352   Записывает в bufferedRequest значение request
355 Если bufferedRequest != null
357   Операция — await writer.WriteAsync(bufferedRequest, cancellationToken)
```

<a id="sym-14361"></a>

## UpdateStatsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 374 · method

```
UpdateStatsAsync(BatchChunkReader chunkReader, BatchOutputWriter outputWriter, Task writeTask, IProgress<IExtractStats> progress, TimeSpan frequency, CancellationToken cancellationToken)
```

AST · строки 374–418

```
376 Объявляет — Stopwatch timer = Stopwatch.StartNew();
377 Объявляет — double lastOutputTime = 0.0;
380 Объявляет — double rateAverageOverTime = 5.0;
381 Объявляет — Queue<(double, ExtractStats)> samples = new();
382 Вызывает samples.Enqueue((0.0, new ExtractStats()))
384 Объявляет — Task? completeTask = null;
385 Цикл с условием — while (completeTask != writeTask)
387   Записывает в completeTask значение await Task.WhenAny(writeTask, Task.Delay(frequency / 4.0, cancellationToken))
389   Объявляет — double timeSeconds = timer.Elapsed.TotalSeconds;
391   Объявляет — ExtractStats stats = new();
392   Записывает в stats.NumFiles значение outputWriter.WrittenFiles
393   Записывает в stats.ExtractSize значение outputWriter.WrittenBytes
394   Вызывает samples.Enqueue((timeSeconds, stats))
396   Объявляет — BatchReaderStats batchStats = chunkReader.GetStats();
397   Записывает в stats.DownloadSize значение batchStats.BytesRead
399   Объявляет — (double TimeSeconds, ExtractStats Stats) firstSample;
400   Цикл с условием — while (samples.TryPeek(out firstSample) && samples.Count > 2 && timeSeconds > firstSample.TimeSeconds + rateAverageOverTime)
402     Вызывает samples.Dequeue()
405   Объявляет — double elapsedSeconds = timeSeconds - firstSample.TimeSeconds;
406   Если elapsedSeconds > 1.0
408     Записывает в stats.ExtractRate значение (stats.ExtractSize - firstSample.Stats.ExtractSize) / elapsedSeconds
409     Записывает в stats.DownloadRate значение (stats.DownloadSize - firstSample.Stats.DownloadSize) / elapsedSeconds
412   Если timeSeconds > lastOutputTime + frequency.TotalSeconds || completeTask == writeTask
414     Вызывает progress.Report(stats)
415     Записывает в lastOutputTime значение timeSeconds
```

<a id="sym-14362"></a>

## CombinePaths

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Extract.cs, строка 422 · method

```
CombinePaths(string basePath, string nextPath)
```

AST · строки 422–432

```
424 Если basePath.Length > 0
426   Возвращает $"{basePath}/{nextPath}"
429 Иначе
430   Возвращает nextPath
```

<a id="sym-14363"></a>

## Update

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 57 · method

```
Update(int count, long size)
```

AST · строки 57–74

```
59 Если _progress != null
61   Под блокировкой — lock (_lockObject)
63     Обновляет Count операцией += с count
64     Обновляет Size операцией += с size
65     Если _timer.Elapsed > TimeSpan.FromSeconds(5.0)
67       Записывает в Rate значение (Size - _lastTotalSize) / _timer.Elapsed.TotalSeconds
68       Записывает в _lastTotalSize значение Size
70       Вызывает FlushInternal()
```

<a id="sym-14364"></a>

## Flush

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 76 · method

```
Flush()
```

AST · строки 76–85

```
78 Если _progress != null
80   Под блокировкой — lock (_lockObject)
82     Вызывает FlushInternal()
```

<a id="sym-14365"></a>

## FlushInternal

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 87 · method

```
FlushInternal()
```

AST · строки 87–91

```
89 Вызывает _progress!.Report(this)
90 Вызывает _timer.Restart()
```

<a id="sym-14366"></a>

## UpdateStatsLogger

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 112 · method

```
UpdateStatsLogger(int totalCount, long totalSize, ILogger logger)
```

Границы Ctags · строки 112–117

```
114 Записывает в _totalCount значение totalCount
115 Записывает в _totalSize значение totalSize
116 Записывает в _logger значение logger
```

<a id="sym-14367"></a>

## Report

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 120 · method

```
Report(IUpdateStats stats)
```

AST · строки 120–138

```
122 Если _totalCount > 0 && _totalSize > 0
124   Вызывает _logger.LogInformation("Copied {NumFiles:n0}/{TotalFiles:n0} files ({Size:n1}/{TotalSize:n1}mb, {Rate:n1}mb/s, {Pct}%)", stats.Count, _totalCount, stats.Size / (1024.0 * 1024.0), _totalSize / (1024.0 * 1024.0), stats.Rate / (1024.0 * 1024.0), (int)((Math.Max(stats.Size, 1) * 100) / Math.Max(_totalSize, 1)))
126 Иначе
126   Если _totalCount > 0
128     Вызывает _logger.LogInformation("Copied {NumFiles:n0}/{TotalFiles:n0} files ({Size:n1}mb, {Rate:n1}mb/s)", stats.Count, _totalCount, stats.Size / (1024.0 * 1024.0), stats.Rate / (1024.0 * 1024.0))
130   Иначе
130     Если _totalSize > 0
132       Вызывает _logger.LogInformation("Copied {NumFiles:n0} files ({Size:n1}/{TotalSize:n1}mb, {Rate:n1}mb/s, {Pct}%)", stats.Count, stats.Size / (1024.0 * 1024.0), _totalSize / (1024.0 * 1024.0), stats.Rate / (1024.0 * 1024.0), (int)((Math.Max(stats.Size, 1) * 100) / Math.Max(_totalSize, 1)))
135     Иначе
136       Вызывает _logger.LogInformation("Copied {NumFiles:n0} files ({Size:n1}mb, {Rate:n1}mb/s)", stats.Count, stats.Size / (1024.0 * 1024.0), stats.Rate / (1024.0 * 1024.0))
```

<a id="sym-14368"></a>

## FileUpdate

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 151 · method

```
FileUpdate(string Path, FileEntryFlags Flags, long Length, IoHash StreamHash, List<ChunkedDataNodeRef> Nodes, DateTime ModTime = default, ReadOnlyMemory<byte> CustomData = default)
```

AST · строки 151–181

```
157 Инициализирует — : this(path, flags, length, chunkedData.StreamHash, [chunkedData.Root], modTime, customData)
158 Пустое тело функции.
```

<a id="sym-14369"></a>

## Compare

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 192 · method

```
Compare(string? x, string? y)
```

AST · строки 192–193

```
193 Результат выражения — -StringComparer.Ordinal.Compare(x, y)
```

<a id="sym-14370"></a>

## Clear

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 209 · method

```
Clear()
```

AST · строки 209–213

```
211 Вызывает Directories.Clear()
212 Вызывает Files.Clear()
```

<a id="sym-14371"></a>

## AddFile

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 220 · method

```
AddFile(string path, FileUpdate? fileUpdate)
```

AST · строки 220–242

```
222 Объявляет — string[] fragments = path.Split(['/', '\\']);
224 Объявляет — DirectoryUpdate lastDir = this;
225 Цикл — for (int idx = 0; idx + 1 < fragments.Length; idx++)
227   Объявляет — DirectoryUpdate? nextDir;
228   Если !lastDir.Directories.TryGetValue(fragments[idx], out nextDir) || nextDir == null
230     Если fileUpdate == null
232       Завершает вызов без значения
235     Записывает в nextDir значение new DirectoryUpdate()
236     Вызывает lastDir.Directories.Add(fragments[idx], nextDir)
238   Записывает в lastDir значение nextDir
241 Записывает в lastDir.Files[fragments[^1]] значение fileUpdate
```

<a id="sym-14372"></a>

## AddFile

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 253 · method

```
AddFile(string path, FileEntryFlags flags, long length, LeafChunkedData chunkedData, DateTime modTime = default, ReadOnlyMemory<byte> customData = default)
```

AST · строки 253–268

```
255 Объявляет — string name = path;
256 Цикл — for (int idx = path.Length - 1; idx >= 0; idx--)
258   Если path[idx] == Path.DirectorySeparatorChar || path[idx] == Path.AltDirectorySeparatorChar
260     Записывает в name значение path.Substring(idx + 1)
261     Выходит из ближайшего цикла или switch — break;
265 Объявляет — FileUpdate update = new(name, flags, length, chunkedData, modTime, customData);
266 Вызывает AddFile(path, update)
267 Возвращает update
```

<a id="sym-14373"></a>

## AddFiles

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 274 · method

```
AddFiles(IEnumerable<FileUpdate> files)
```

AST · строки 274–281

```
276 Объявляет — IEnumerator<FileUpdate> enumerator = files.GetEnumerator();
277 Если enumerator.MoveNext()
279   Вызывает AddFiles(String.Empty, enumerator)
```

<a id="sym-14374"></a>

## AddFiles

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 283 · method

```
AddFiles(ReadOnlySpan<char> prefix, IEnumerator<FileUpdate> files)
```

AST · строки 283–322

```
285 Цикл — for (; ; )
287   Объявляет — FileUpdate fileUpdate = files.Current;
288   Если fileUpdate.Path.Length < prefix.Length || !fileUpdate.Path.AsSpan().StartsWith(prefix, FileSystemReference.Comparison)
290     Возвращает true
293   Объявляет — int nextDirLength = fileUpdate.Path.AsSpan(prefix.Length).IndexOfAny(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
294   Если nextDirLength == -1
296     Объявляет — string fileName = fileUpdate.Path.Substring(prefix.Length);
297     Записывает в Files[fileName] значение fileUpdate
299     Если !files.MoveNext()
301       Возвращает false
305   Иначе
306     Объявляет — string dirName = fileUpdate.Path.Substring(prefix.Length, nextDirLength);
308     Объявляет — DirectoryUpdate? nextTree;
309     Если !Directories.TryGetValue(dirName, out nextTree) || nextTree == null
311       Записывает в nextTree значение new DirectoryUpdate()
312       Записывает в Directories[dirName] значение nextTree
315     Объявляет — ReadOnlySpan<char> nextPrefix = fileUpdate.Path.AsSpan(0, prefix.Length + nextDirLength + 1);
316     Если !nextTree.AddFiles(nextPrefix, files)
318       Возвращает false
```

<a id="sym-14375"></a>

## WriteInteriorNodesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 327 · method

```
WriteInteriorNodesAsync(IBlobWriter writer, InteriorChunkedDataNodeOptions interiorNodeOptions, CancellationToken cancellationToken)
```

AST · строки 327–343

```
329 Перебор — foreach (DirectoryUpdate? directoryUpdate in Directories.Values)
331   Если directoryUpdate != null
333     Операция — await directoryUpdate.WriteInteriorNodesAsync(writer, interiorNodeOptions, cancellationToken)
336 Перебор — foreach (FileUpdate? fileUpdate in Files.Values)
338   Если fileUpdate != null
340     Операция — await fileUpdate.WriteInteriorNodesAsync(writer, interiorNodeOptions, cancellationToken)
```

<a id="sym-14376"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 354 · method

```
AddFilesAsync(this IBlobWriter writer, DirectoryReference baseDir, ChunkingOptions? options = null, IProgress<IUpdateStats>? progress = null, CancellationToken cancellationToken = default)
```

AST · строки 354–359

```
356 Объявляет — DirectoryNode outputNode = new();
357 Операция — await outputNode.AddFilesAsync(baseDir, DirectoryReference.EnumerateFiles(baseDir, "*", SearchOption.AllDirectories), writer, options, progress, cancellationToken)
358 Возвращает await writer.WriteBlobAsync(outputNode, cancellationToken: cancellationToken)
```

<a id="sym-14377"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 364 · method

```
AddFilesAsync(this IBlobWriter writer, DirectoryInfo baseDir, IReadOnlyList<FileInfo> files, ChunkingOptions? options = null, IProgress<IUpdateStats>? progress = null, CancellationToken cancellationToken = default)
```

AST · строки 364–369

```
366 Объявляет — DirectoryNode outputNode = new();
367 Операция — await outputNode.AddFilesAsync(baseDir, files, writer, options, progress, cancellationToken)
368 Возвращает await writer.WriteBlobAsync(outputNode, cancellationToken: cancellationToken)
```

<a id="sym-14378"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 374 · method

```
AddFilesAsync(this IBlobWriter writer, DirectoryReference baseDir, IReadOnlyList<FileReference> files, ChunkingOptions? options = null, IProgress<IUpdateStats>? progress = null, CancellationToken cancellationToken = default)
```

AST · строки 374–379

```
376 Объявляет — DirectoryNode outputNode = new();
377 Операция — await outputNode.AddFilesAsync(baseDir, files, writer, options, progress, cancellationToken)
378 Возвращает await writer.WriteBlobAsync(outputNode, cancellationToken: cancellationToken)
```

<a id="sym-14379"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 382 · method

```
AddFilesAsync(this DirectoryNode directoryNode, DirectoryInfo directoryInfo, IBlobWriter writer, ChunkingOptions? options = null, IProgress<IUpdateStats>? progress = null, CancellationToken cancellationToken = default)
```

AST · строки 382–385

```
384 Операция — await directoryNode.AddFilesAsync(new DirectoryReference(directoryInfo), directoryInfo.EnumerateFiles("*", SearchOption.AllDirectories).ToList(), writer, options, progress, cancellationToken)
```

<a id="sym-14380"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 388 · method

```
AddFilesAsync(this DirectoryNode directoryNode, DirectoryReference baseDir, IEnumerable<FileReference> files, IBlobWriter writer, ChunkingOptions? options = null, IProgress<IUpdateStats>? progress = null, CancellationToken cancellationToken = default)
```

AST · строки 388–391

```
390 Возвращает directoryNode.AddFilesAsync(baseDir, files.Select(x => x.ToFileInfo()).ToList(), writer, options, progress, cancellationToken)
```

<a id="sym-14381"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 394 · method

```
AddFilesAsync(this DirectoryNode directoryNode, DirectoryInfo baseDir, IEnumerable<FileInfo> files, IBlobWriter writer, ChunkingOptions? options = null, IProgress<IUpdateStats>? progress = null, CancellationToken cancellationToken = default)
```

AST · строки 394–397

```
396 Возвращает directoryNode.AddFilesAsync(new DirectoryReference(baseDir), files.ToList(), writer, options, progress, cancellationToken)
```

<a id="sym-14382"></a>

## UpdateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 406 · method

```
UpdateAsync(this DirectoryNode directoryNode, IEnumerable<FileUpdate> updates, IBlobWriter writer, CancellationToken cancellationToken = default)
```

AST · строки 406–411

```
408 Объявляет — DirectoryUpdate update = new();
409 Вызывает update.AddFiles(updates)
410 Возвращает directoryNode.UpdateAsync(update, writer, cancellationToken)
```

<a id="sym-14383"></a>

## UpdateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 420 · method

```
UpdateAsync(this DirectoryNode directoryNode, DirectoryUpdate update, IBlobWriter writer, CancellationToken cancellationToken = default)
```

AST · строки 420–447

```
422 Перебор — foreach ((string name, DirectoryUpdate? directory) in update.Directories)
424   Если directory == null
426     Вызывает directoryNode.DeleteDirectory(name)
429   Иначе
430     Объявляет — DirectoryNode? childNode = await directoryNode.TryOpenDirectoryAsync(name, cancellationToken);
431     Обновляет childNode операцией ??= с new DirectoryNode()
432     Операция — await childNode.UpdateAsync(directory, writer, cancellationToken)
433     Объявляет — IHashedBlobRef<DirectoryNode> handle = await writer.WriteBlobAsync<DirectoryNode>(childNode, cancellationToken);
434     Вызывает directoryNode.DeleteDirectory(name)
435     Вызывает directoryNode.AddDirectory(new DirectoryEntry(name, childNode.Length, handle))
438 Перебор — foreach ((string name, FileUpdate? file) in update.Files)
440   Вызывает directoryNode.DeleteFile(name)
441   Если file != null
443     Операция — await file.WriteInteriorNodesAsync(writer, new ChunkingOptions().InteriorOptions, cancellationToken)
444     Вызывает directoryNode.AddFile(new FileEntry(name, file.Flags, file.Length, file.StreamHash, file.Nodes[0], file.ModTime, file.CustomData))
```

<a id="sym-14384"></a>

## AddFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 459 · method

```
AddFilesAsync(this DirectoryNode directoryNode, DirectoryReference baseDir, IEnumerable<FileInfo> files, IBlobWriter writer, ChunkingOptions? options = null, IProgress<IUpdateStats>? progress = null, CancellationToken cancellationToken = default)
```

AST · строки 459–516

```
461 Обновляет options операцией ??= с new ChunkingOptions()
463 Объявляет — UpdateStats? updateStats = null;
464 Если progress != null
466   Записывает в updateStats значение new UpdateStats(progress)
469 Объявляет — DirectoryUpdate update = new();
472 Объявляет — const long MaxBatchSize = 2 * 1024 * 1024 * 1024L;
473 Область использования — using (IEnumerator<FileInfo> fileEnumerator = files.GetEnumerator())
475   Объявляет — List<FileInfo> batch = [];
476   Цикл — for (bool moreData = fileEnumerator.MoveNext(); moreData;)
478     Вызывает batch.Clear()
481     Объявляет — long batchSize = 0;
482     Цикл с условием — while (batchSize < MaxBatchSize && moreData)
484       Объявляет — FileInfo file = fileEnumerator.Current;
485       Вызывает batch.Add(file)
486       Обновляет batchSize операцией += с file.Length
487       Записывает в moreData значение fileEnumerator.MoveNext()
491     Объявляет — List<(int Start, int Count)> partitions = ComputePartitions(batch, batchSize);
492     Объявляет — LeafChunkedData[] leafChunkedFiles = new LeafChunkedData[batch.Count];
493     Если partitions.Count == 1
495       Операция — await CreateLeafChunkNodesAsync(writer, batch, leafChunkedFiles, 0, batch.Count, updateStats, options, cancellationToken)
498     Иначе
499       Операция — await Parallel.ForEachAsync(partitions, cancellationToken, (filePartition, ctx) => CreateLeafChunkNodesAsync(writer, batch, leafChunkedFiles, filePartition.Start, filePartition.Count, updateStats, options, cancellationToken))
503     Цикл — for (int idx = 0; idx < batch.Count; idx++)
505       Объявляет — FileInfo file = batch[idx];
507       Объявляет — FileEntryFlags flags = FileEntry.GetPermissions(file);
508       Объявляет — FileUpdate entry = new(file.Name, flags, file.Length, leafChunkedFiles[idx], file.LastWriteTimeUtc);
509       Вызывает update.AddFile(new FileReference(file).MakeRelativeTo(baseDir), entry)
515 Операция — await directoryNode.UpdateAsync(update, writer, cancellationToken)
```

<a id="sym-14385"></a>

## ComputePartitions

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 518 · method

```
ComputePartitions(IReadOnlyList<FileInfo> files, long totalSize)
```

AST · строки 518–552

```
521 Объявляет — const int MaxPartitions = 16;
524 Объявляет — const long MinSizePerPartition = 1024 * 1024;
527 Объявляет — int numPartitions = 1 + (int)Math.Min(totalSize / MinSizePerPartition, MaxPartitions);
530 Объявляет — List<(int Index, int Count)> partitions = [];
532 Объявляет — long writtenSize = 0;
533 Объявляет — long remainingSizeForPartition = 0;
535 Объявляет — int startIndex = 0;
536 Цикл — for (int index = 0; index < files.Count; index++)
538   Объявляет — FileInfo file = files[index];
539   Если file.Length >= remainingSizeForPartition && partitions.Count < numPartitions
541     Записывает в remainingSizeForPartition значение (totalSize - writtenSize) / (numPartitions - partitions.Count)
542     Вызывает partitions.Add((startIndex, index - startIndex))
543     Записывает в startIndex значение index
546   Обновляет writtenSize операцией += с file.Length
547   Обновляет remainingSizeForPartition операцией -= с file.Length
550 Вызывает partitions.Add((startIndex, files.Count - startIndex))
551 Возвращает partitions
```

<a id="sym-14386"></a>

## CreateLeafChunkNodesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 554 · method

```
CreateLeafChunkNodesAsync(IBlobWriter writer, IReadOnlyList<FileInfo> files, LeafChunkedData[] leafChunks, int start, int count, UpdateStats? updateStats, ChunkingOptions options, CancellationToken cancellationToken)
```

AST · строки 554–568

```
556 Объявляет — await using IBlobWriter writerFork = writer.Fork();
558 Объявляет — byte[] buffer = new byte[20 * 1024 * 1024];
559 Область использования — await using (AsyncPipeline pipeline = new(cancellationToken))
561   Объявляет — ContentChunker chunker = new ParallelBuzHashChunker(pipeline, buffer, options.LeafOptions);
562   Записывает в _ значение pipeline.AddTask(ctx => WriteInputsAsync(files, start, count, chunker.SourceWriter, ctx))
563   Записывает в _ значение pipeline.AddTask(ctx => HandleOutputsAsync(chunker.OutputReader, writerFork, leafChunks, updateStats, ctx))
564   Операция — await pipeline.WaitForCompletionAsync()
567 Операция — await writerFork.FlushAsync(cancellationToken)
```

<a id="sym-14387"></a>

## WriteInputsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 570 · method

```
WriteInputsAsync(IReadOnlyList<FileInfo> files, int start, int count, ChannelWriter<ChunkerSource> sourceWriter, CancellationToken cancellationToken)
```

AST · строки 570–578

```
572 Цикл — for (int idx = start; idx < start + count; idx++)
574   Объявляет — FileChunkerSource source = new(files[idx], idx);
575   Операция — await sourceWriter.WriteAsync(source, cancellationToken)
577 Вызывает sourceWriter.Complete()
```

<a id="sym-14388"></a>

## HandleOutputsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 580 · method

```
HandleOutputsAsync(ChannelReader<ChunkerOutput> outputReader, IBlobWriter writerFork, LeafChunkedData[] leafChunks, UpdateStats? updateStats, CancellationToken cancellationToken)
```

AST · строки 580–591

```
582 Цикл с условием — while (await outputReader.WaitToReadAsync(cancellationToken))
584   Объявляет — ChunkerOutput? output;
585   Если outputReader.TryRead(out output)
587     Объявляет — int idx = (int)output.UserData!;
588     Записывает в leafChunks[idx] значение await LeafChunkedDataNode.CreateFromChunkerOutputAsync(writerFork, output, updateStats, cancellationToken)
```

<a id="sym-14389"></a>

## CopyFromZipStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.Update.cs, строка 601 · method

```
CopyFromZipStreamAsync(this DirectoryNode directoryNode, Stream stream, IBlobWriter writer, ChunkingOptions options, CancellationToken cancellationToken = default)
```

AST · строки 601–638

```
604 Объявляет — List<(ZipArchiveEntry, LeafChunkedData)> entries = [];
605 Область использования — using (ZipArchive archive = new(stream, ZipArchiveMode.Read, true))
607   Перебор — foreach (ZipArchiveEntry entry in archive.Entries)
609     Если entry.Name.Length > 0
611       Операция — #pragma warning disable CA1849 // ZipArchiveEntry.Open() has no async equivalent
612       Область использования — using (Stream entryStream = entry.Open()) #pragma warning restore CA1849
615         Объявляет — LeafChunkedData leafChunkedData = await LeafChunkedDataNode.CreateFromStreamAsync(writer, entryStream, options.LeafOptions, cancellationToken);
616         Вызывает entries.Add((entry, leafChunkedData))
623 Объявляет — List<FileUpdate> updates = [];
624 Перебор — foreach ((ZipArchiveEntry entry, LeafChunkedData leafChunkedFile) in entries)
626   Объявляет — FileEntryFlags flags = FileEntryFlags.None;
627   Если (entry.ExternalAttributes & (0b_001_001_001 << 16)) != 0
629     Обновляет flags операцией |= с FileEntryFlags.Executable
632   Объявляет — ChunkedData chunkedFile = await InteriorChunkedDataNode.CreateTreeAsync(leafChunkedFile, options.InteriorOptions, writer, cancellationToken);
633   Вызывает updates.Add(new FileUpdate(entry.FullName, flags, entry.Length, chunkedFile, entry.LastWriteTime.UtcDateTime))
637 Операция — await directoryNode.UpdateAsync(updates, writer, cancellationToken)
```

<a id="sym-14390"></a>

## DirectoryNodeZipStream

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 48 · method

```
DirectoryNodeZipStream(IBlobRef<DirectoryNode> node, FileFilter? filter, ILogger? logger)
```

Границы Ctags · строки 48–53

```
50 Записывает в _pipe значение new Pipe()
51 Записывает в _backgroundTask значение BackgroundTask.StartNew(ctx => CopyToPipeAsync(node, filter, _pipe.Writer, logger, ctx))
52 Записывает в _logger значение logger
```

<a id="sym-14391"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 56 · method

```
Dispose(bool disposing)
```

AST · строки 56–66

```
58 Операция — #pragma warning disable VSTHRD002
59 Если disposing
61   Вызывает _backgroundTask.DisposeAsync().AsTask().Wait()
63 Операция — #pragma warning restore VSTHRD002
65 Вызывает base.Dispose(disposing)
```

<a id="sym-14392"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 69 · method

```
DisposeAsync()
```

AST · строки 69–74

```
71 Операция — await _backgroundTask.DisposeAsync()
73 Операция — await base.DisposeAsync()
```

<a id="sym-14393"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 77 · method

```
ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 77–110

```
79 Цикл с условием — while (_current.Length == 0)
81   Объявляет — ReadResult result = await _pipe.Reader.ReadAsync(cancellationToken);
82   Записывает в _current значение result.Buffer
84   Если result.IsCompleted && _current.Length == 0
87     Операция — await _backgroundTask.StopAsync(cancellationToken)
88     Вызывает _logger?.LogInformation("Zip file pipe was read to end")
89     Возвращает 0
93 Объявляет — int initialSize = buffer.Length;
94 Цикл с условием — while (buffer.Length > 0 && _current.Length > 0)
96   Объявляет — int copy = Math.Min(buffer.Length, _current.First.Length);
97   Вызывает _current.First.Slice(0, copy).CopyTo(buffer)
98   Записывает в _current значение _current.Slice(copy)
99   Записывает в buffer значение buffer.Slice(copy)
102 Если _current.Length == 0
104   Вызывает _pipe.Reader.AdvanceTo(_current.End)
107 Объявляет — int length = initialSize - buffer.Length;
108 Обновляет _position операцией += с length
109 Возвращает length
```

<a id="sym-14394"></a>

## CopyToPipeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 112 · method

```
CopyToPipeAsync(IBlobRef<DirectoryNode> node, FileFilter? filter, PipeWriter writer, ILogger? logger, CancellationToken cancellationToken)
```

AST · строки 112–117

```
114 Объявляет — using Stream outputStream = writer.AsStream();
115 Объявляет — using ZipArchive archive = new(outputStream, ZipArchiveMode.Create);
116 Операция — await CopyFilesAsync(node, "", filter, archive, logger, cancellationToken)
```

<a id="sym-14395"></a>

## CopyFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 119 · method

```
CopyFilesAsync(IBlobRef<DirectoryNode> directoryRef, string prefix, FileFilter? filter, ZipArchive archive, ILogger? logger, CancellationToken cancellationToken)
```

AST · строки 119–163

```
121 Объявляет — DirectoryNode directory = await directoryRef.ReadBlobAsync(cancellationToken);
123 Объявляет — int numDirs = directory.Directories.Count;
124 Объявляет — int numFiles = directory.Files.Count;
126 Объявляет — int numCopiedDirs = 0;
127 Перебор — foreach (DirectoryEntry directoryEntry in directory.Directories)
129   Объявляет — string directoryPath = $"{prefix}{directoryEntry.Name}/";
130   Если filter == null || filter.PossiblyMatches(directoryPath)
132     Операция — await CopyFilesAsync(directoryEntry.Handle, directoryPath, filter, archive, logger, cancellationToken)
134   Операция — numCopiedDirs++
137 Объявляет — int numCopiedFiles = 0;
138 Перебор — foreach (FileEntry fileEntry in directory.Files)
140   Объявляет — string filePath = $"{prefix}{fileEntry}";
141   Если filter == null || filter.Matches(filePath)
143     Объявляет — ZipArchiveEntry entry = archive.CreateEntry(filePath);
145     Если (fileEntry.Flags & FileEntryFlags.Executable) != 0
147       Обновляет entry.ExternalAttributes операцией |= с 0b_111_111_101 << 16
150     Иначе
151       Обновляет entry.ExternalAttributes операцией |= с 0b_110_110_100 << 16
154     Операция — #pragma warning disable CA1849 // ZipArchiveEntry.Open() has no async equivalent
155     Объявляет — using Stream entryStream = entry.Open();
156     Операция — #pragma warning restore CA1849
157     Операция — await fileEntry.CopyToStreamAsync(entryStream, cancellationToken)
159   Операция — numCopiedFiles++
162 Вызывает logger?.LogInformation("Zip file path {Prefix} has {NumCopiedDirectories}/{NumDirectories} directories, {NumCopiedFiles}/{NumFiles} files", prefix, numCopiedDirs, numDirs, numCopiedFiles, numFiles)
```

<a id="sym-14396"></a>

## Flush

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 166 · method

```
Flush()
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-14397"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 172 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 172–172

```
172 Результат выражения — ReadAsync(buffer.AsMemory(offset, count)).AsTask().Result
```

<a id="sym-14398"></a>

## Seek

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 176 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 176–176

```
176 Результат выражения — throw new NotSupportedException()
```

<a id="sym-14399"></a>

## SetLength

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 179 · method

```
SetLength(long value)
```

AST · строки 179–179

```
179 Результат выражения — throw new NotSupportedException()
```

<a id="sym-14400"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 182 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 182–182

```
182 Результат выражения — throw new NotSupportedException()
```

<a id="sym-14401"></a>

## AsZipStream

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.ZipStream.cs, строка 197 · method

```
AsZipStream(this IBlobRef<DirectoryNode> directoryRef, FileFilter? filter = null, ILogger? logger = null)
```

AST · строки 197–198

```
198 Результат выражения — new DirectoryNodeZipStream(directoryRef, filter, logger)
```

<a id="sym-14402"></a>

## DirectoryNode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 75 · method

```
DirectoryNode(DirectoryFlags flags = DirectoryFlags.None)
```

Границы Ctags · строки 75–78

```
77 Записывает в Flags значение flags
```

<a id="sym-14403"></a>

## Clear

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 83 · method

```
Clear()
```

AST · строки 83–87

```
85 Вызывает _nameToFileEntry.Clear()
86 Вызывает _nameToDirectoryEntry.Clear()
```

<a id="sym-14404"></a>

## Contains

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 94 · method

```
Contains(string name)
```

AST · строки 94–94

```
94 Результат выражения — TryGetFileEntry(name, out _) || TryGetDirectoryEntry(name, out _)
```

<a id="sym-14405"></a>

## ValidateEntryName

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 116 · method

```
ValidateEntryName(string name)
```

AST · строки 116–130

```
118 Если name.Length == 0 || name == "." || name == ".." || name.IndexOfAny(s_pathComponentSeparators) >= 0 || Path.IsPathRooted(name) || name.IndexOfAny(Path.GetInvalidFileNameChars()) >= 0 || name[^1] == '.' || name[^1] == ' ' || !String.Equals(Path.GetFileName(name), name, StringComparison.Ordinal)
128   Выбрасывает исключение — throw new InvalidDataException($"Directory node entry name '{name}' is not a valid path component");
```

<a id="sym-14406"></a>

## AddFile

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 138 · method

```
AddFile(FileEntry entry)
```

AST · строки 138–141

```
140 Записывает в _nameToFileEntry[entry.Name] значение entry
```

<a id="sym-14407"></a>

## AddFile

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 150 · method

```
AddFile(string name, FileEntryFlags flags, ChunkedData data)
```

AST · строки 150–155

```
152 Объявляет — FileEntry entry = new(name, flags, data);
153 Вызывает AddFile(entry)
154 Возвращает entry
```

<a id="sym-14408"></a>

## GetFileEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 162 · method

```
GetFileEntry(string name)
```

AST · строки 162–162

```
162 Результат выражения — _nameToFileEntry[name]
```

<a id="sym-14409"></a>

## TryGetFileEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 170 · method

```
TryGetFileEntry(string name, [NotNullWhen(true)] out FileEntry? entry)
```

AST · строки 170–170

```
170 Результат выражения — _nameToFileEntry.TryGetValue(name, out entry)
```

<a id="sym-14410"></a>

## OpenFile

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 177 · method

```
OpenFile(string name)
```

AST · строки 177–177

```
177 Результат выражения — GetFileEntry(name).OpenAsStream()
```

<a id="sym-14411"></a>

## TryOpenFile

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 184 · method

```
TryOpenFile(string name)
```

AST · строки 184–195

```
186 Объявляет — FileEntry? entry;
187 Если TryGetFileEntry(name, out entry)
189   Возвращает entry.OpenAsStream()
192 Иначе
193   Возвращает null
```

<a id="sym-14412"></a>

## DeleteFile

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 202 · method

```
DeleteFile(string name)
```

AST · строки 202–202

```
202 Результат выражения — _nameToFileEntry.Remove(name)
```

<a id="sym-14413"></a>

## GetFileEntryByPathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 210 · method

```
GetFileEntryByPathAsync(string path, CancellationToken cancellationToken = default)
```

AST · строки 210–236

```
212 Объявляет — FileEntry? fileEntry;
214 Объявляет — int slashIdx = path.LastIndexOf('/');
215 Если slashIdx == -1
217   Если !TryGetFileEntry(path, out fileEntry)
219     Возвращает null
223 Иначе
224   Объявляет — DirectoryNode? directoryNode = await GetDirectoryByPathAsync(path.Substring(0, slashIdx), cancellationToken);
225   Если directoryNode == null
227     Возвращает null
229   Если !directoryNode.TryGetFileEntry(path.Substring(slashIdx + 1), out fileEntry)
231     Возвращает null
235 Возвращает fileEntry
```

<a id="sym-14414"></a>

## GetDirectoryByPathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 244 · method

```
GetDirectoryByPathAsync(string path, CancellationToken cancellationToken = default)
```

AST · строки 244–244

```
244 Результат выражения — GetDirectoryByPathAsync(this, path, cancellationToken)
```

<a id="sym-14415"></a>

## GetDirectoryByPathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 246 · method

```
GetDirectoryByPathAsync(DirectoryNode directoryNode, string path, CancellationToken cancellationToken = default)
```

AST · строки 246–273

```
248 Цикл с условием — while (path.Length > 0)
250   Объявляет — string directoryName;
252   Объявляет — int slashIdx = path.IndexOf('/', StringComparison.Ordinal);
253   Если slashIdx == -1
255     Записывает в directoryName значение path
256     Записывает в path значение String.Empty
259   Иначе
260     Записывает в directoryName значение path.Substring(0, slashIdx)
261     Записывает в path значение path.Substring(slashIdx + 1)
264   Объявляет — DirectoryEntry? directoryEntry;
265   Если !directoryNode.TryGetDirectoryEntry(directoryName, out directoryEntry)
267     Возвращает null
270   Записывает в directoryNode значение await directoryEntry.Handle.ReadBlobAsync(cancellationToken)
272 Возвращает directoryNode
```

<a id="sym-14416"></a>

## DeleteFileByPathAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 281 · method

```
DeleteFileByPathAsync(string path, CancellationToken cancellationToken = default)
```

AST · строки 281–298

```
283 Объявляет — string remainingPath = path;
284 Цикл — for (DirectoryNode? directory = this; directory != null;)
286   Объявляет — int length = remainingPath.IndexOf('/', StringComparison.Ordinal);
287   Если length == -1
289     Возвращает directory.DeleteFile(remainingPath)
291   Если length > 0
293     Записывает в directory значение await directory.TryOpenDirectoryAsync(remainingPath.Substring(0, length), cancellationToken)
295   Записывает в remainingPath значение remainingPath.Substring(length + 1)
297 Возвращает false
```

<a id="sym-14417"></a>

## AddDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 308 · method

```
AddDirectory(DirectoryEntry entry)
```

AST · строки 308–316

```
310 Если TryGetFileEntry(entry.Name, out _)
312   Выбрасывает исключение — throw new ArgumentException($"A file with the name '{entry.Name}' already exists in this directory", nameof(entry));
315 Вызывает _nameToDirectoryEntry.Add(entry.Name, entry)
```

<a id="sym-14418"></a>

## GetDirectoryEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 323 · method

```
GetDirectoryEntry(string name)
```

AST · строки 323–323

```
323 Результат выражения — _nameToDirectoryEntry[name]
```

<a id="sym-14419"></a>

## TryGetDirectoryEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 331 · method

```
TryGetDirectoryEntry(string name, [NotNullWhen(true)] out DirectoryEntry? entry)
```

AST · строки 331–331

```
331 Результат выражения — _nameToDirectoryEntry.TryGetValue(name, out entry)
```

<a id="sym-14420"></a>

## OpenDirectoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 339 · method

```
OpenDirectoryAsync(string name, CancellationToken cancellationToken = default)
```

AST · строки 339–347

```
341 Объявляет — DirectoryNode? directoryNode = await TryOpenDirectoryAsync(name, cancellationToken);
342 Если directoryNode == null
344   Выбрасывает исключение — throw new DirectoryNotFoundException();
346 Возвращает directoryNode
```

<a id="sym-14421"></a>

## TryOpenDirectoryAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 355 · method

```
TryOpenDirectoryAsync(string name, CancellationToken cancellationToken = default)
```

AST · строки 355–365

```
357 Если TryGetDirectoryEntry(name, out DirectoryEntry? entry)
359   Возвращает await entry.Handle.ReadBlobAsync(cancellationToken)
362 Иначе
363   Возвращает null
```

<a id="sym-14422"></a>

## DeleteDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 372 · method

```
DeleteDirectory(string name)
```

AST · строки 372–372

```
372 Результат выражения — _nameToDirectoryEntry.Remove(name)
```

<a id="sym-14423"></a>

## DirectoryNodeConverter

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 384 · method

```
DirectoryNodeConverter()
```

Границы Ctags · строки 384–386

```
386 Пустое тело функции.
```

<a id="sym-14424"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 395 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 395–450

```
397 Объявляет — DirectoryNode directoryNode = new((DirectoryFlags)reader.ReadUnsignedVarInt());
399 Объявляет — int fileCount = (int)reader.ReadUnsignedVarInt();
400 Цикл — for (int idx = 0; idx < fileCount; idx++)
402   Объявляет — IHashedBlobRef<ChunkedDataNode> targetHandle = reader.ReadBlobRef<ChunkedDataNode>();
404   Объявляет — ChunkedDataNodeType targetType = ChunkedDataNodeType.Unknown;
405   Если reader.Version >= 2
407     Записывает в targetType значение (ChunkedDataNodeType)reader.ReadUnsignedVarInt()
410   Объявляет — uint rollingHash = 0;
411   Если targetType == ChunkedDataNodeType.Leaf && reader.Version >= (int)HordeApiVersion.AddRollingHashesForLeafNodes
413     Записывает в rollingHash значение reader.ReadUInt32()
416   Объявляет — string name = reader.ReadString();
417   Вызывает DirectoryNode.ValidateEntryName(name)
418   Объявляет — FileEntryFlags flags = (FileEntryFlags)reader.ReadUnsignedVarInt();
419   Объявляет — long length = (long)reader.ReadUnsignedVarInt();
420   Объявляет — IoHash streamHash = reader.ReadIoHash();
421   Объявляет — ChunkedDataNodeRef target = new(targetType, length, rollingHash, targetHandle);
423   Объявляет — DateTime modTime = default;
424   Если (flags & FileEntryFlags.HasModTime) != 0
426     Записывает в modTime значение new DateTime((long)reader.ReadUnsignedVarInt())
429   Объявляет — ReadOnlyMemory<byte> customData = default;
430   Если (flags & FileEntryFlags.HasCustomData) != 0
432     Записывает в customData значение reader.ReadVariableLengthBytes()
435   Вызывает directoryNode.AddFile(new FileEntry(name, flags, length, streamHash, target, modTime, customData))
438 Объявляет — int directoryCount = (int)reader.ReadUnsignedVarInt();
439 Цикл — for (int idx = 0; idx < directoryCount; idx++)
441   Объявляет — IHashedBlobRef<DirectoryNode> directoryHandle = reader.ReadBlobRef<DirectoryNode>();
442   Объявляет — long length = (long)reader.ReadUnsignedVarInt();
443   Объявляет — string name = reader.ReadString();
444   Вызывает DirectoryNode.ValidateEntryName(name)
446   Вызывает directoryNode.AddDirectory(new DirectoryEntry(name, length, directoryHandle))
449 Возвращает directoryNode
```

<a id="sym-14425"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 453 · method

```
Write(IBlobWriter writer, DirectoryNode value, BlobSerializerOptions options)
```

AST · строки 453–503

```
455 Вызывает writer.WriteUnsignedVarInt((ulong)value.Flags)
457 Вызывает writer.WriteUnsignedVarInt(value.Files.Count)
458 Перебор — foreach (FileEntry fileEntry in value.Files)
460   Вызывает writer.WriteBlobRef(fileEntry.Target)
461   Вызывает writer.WriteUnsignedVarInt((int)fileEntry.Target.Type)
463   Если _writeVersion >= HordeApiVersion.AddRollingHashesForLeafNodes && fileEntry.Target.Type == ChunkedDataNodeType.Leaf
465     Вызывает writer.WriteUInt32(fileEntry.Target.RollingHash)
468   Объявляет — FileEntryFlags flags = fileEntry.Flags & ~(FileEntryFlags.HasCustomData | FileEntryFlags.HasModTime);
469   Если fileEntry.CustomData.Length > 0
471     Обновляет flags операцией |= с FileEntryFlags.HasCustomData
473   Если _writeVersion >= HordeApiVersion.AddFileModTimes && fileEntry.ModTime != default
475     Обновляет flags операцией |= с FileEntryFlags.HasModTime
478   Вызывает writer.WriteString(fileEntry.Name)
479   Вызывает writer.WriteUnsignedVarInt((ulong)flags)
480   Вызывает writer.WriteUnsignedVarInt((ulong)fileEntry.Length)
481   Вызывает writer.WriteIoHash(fileEntry.Hash)
483   Если (flags & FileEntryFlags.HasModTime) != 0
485     Вызывает writer.WriteUnsignedVarInt((ulong)fileEntry.ModTime.Ticks)
488   Если (flags & FileEntryFlags.HasCustomData) != 0
490     Вызывает writer.WriteVariableLengthBytes(fileEntry.CustomData.Span)
494 Вызывает writer.WriteUnsignedVarInt(value.Directories.Count)
495 Перебор — foreach (DirectoryEntry directoryEntry in value.Directories)
497   Вызывает writer.WriteBlobRef(directoryEntry.Handle)
498   Вызывает writer.WriteUnsignedVarInt((ulong)directoryEntry.Length)
499   Вызывает writer.WriteString(directoryEntry.Name)
502 Возвращает GetBlobType(_writeVersion)
```

<a id="sym-14426"></a>

## GetBlobType

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 505 · method

```
GetBlobType(HordeApiVersion version)
```

AST · строки 505–521

```
507 Объявляет — int blobVersion;
508 Если version >= HordeApiVersion.AddRollingHashesForLeafNodes
510   Записывает в blobVersion значение (int)HordeApiVersion.AddRollingHashesForLeafNodes
512 Иначе
512   Если version >= HordeApiVersion.AddFileModTimes
514     Записывает в blobVersion значение (int)HordeApiVersion.AddFileModTimes
517   Иначе
518     Записывает в blobVersion значение 2
520 Возвращает new BlobType(DirectoryNode.BlobTypeGuid, blobVersion)
```

<a id="sym-14427"></a>

## DirectoryNodeRef

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 529 · method

```
DirectoryNodeRef(long Length, IHashedBlobRef<DirectoryNode> Handle)
```

Комментарий исходника

```
<summary>
Reference to a directory node, including the target hash and length
</summary>
<param name="Length">Sum total of all the file lengths in this directory tree</param>
<param name="Handle">Handle to the target node</param>
```

<a id="sym-14428"></a>

## DirectoryEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/DirectoryNode.cs, строка 535 · method

```
DirectoryEntry(string Name, long Length, IHashedBlobRef<DirectoryNode> Handle)
```

Границы Ctags · строки 535–537

```
536 Пустое тело функции.
```

<a id="sym-14429"></a>

## FileEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 97 · method

```
FileEntry(string name, FileEntryFlags flags, ChunkedData chunkedData, DateTime modTime = default, ReadOnlyMemory<byte> customData = default)
```

Границы Ctags · строки 97–100

```
99 Пустое тело функции.
```

<a id="sym-14430"></a>

## FileEntry

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 105 · method

```
FileEntry(string name, FileEntryFlags flags, long length, IoHash hash, ChunkedDataNodeRef target, DateTime modTime = default, ReadOnlyMemory<byte> customData = default)
```

Границы Ctags · строки 105–124

```
107 Обновляет flags операцией &= с ~(FileEntryFlags.HasModTime | FileEntryFlags.HasCustomData)
108 Если modTime != default
110   Обновляет flags операцией |= с FileEntryFlags.HasModTime
112 Если customData.Length > 0
114   Обновляет flags операцией |= с FileEntryFlags.HasCustomData
117 Записывает в Name значение name
118 Записывает в Flags значение flags
119 Записывает в Length значение length
120 Записывает в Hash значение hash
121 Записывает в Target значение target
122 Записывает в ModTime значение modTime
123 Записывает в CustomData значение customData
```

<a id="sym-14431"></a>

## OpenAsStream

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 130 · method

```
OpenAsStream()
```

AST · строки 130–131

```
131 Результат выражения — Target.OpenAsStream()
```

<a id="sym-14432"></a>

## CopyToStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 138 · method

```
CopyToStreamAsync(Stream outputStream, CancellationToken cancellationToken = default)
```

AST · строки 138–139

```
139 Результат выражения — Target.CopyToStreamAsync(outputStream, cancellationToken)
```

<a id="sym-14433"></a>

## ReadAllBytesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 145 · method

```
ReadAllBytesAsync(CancellationToken cancellationToken = default)
```

AST · строки 145–146

```
146 Результат выражения — Target.ReadAllBytesAsync(cancellationToken)
```

<a id="sym-14434"></a>

## CopyToFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 154 · method

```
CopyToFileAsync(FileInfo file, CancellationToken cancellationToken)
```

AST · строки 154–165

```
156 Защищённый блок — try
158   Операция — await Target.CopyToFileAsync(file, cancellationToken)
159   Вызывает SetPermissions(file, Flags)
161   Обработчик исключения — catch (Exception ex) when (ex is not OperationCanceledException)
163     Выбрасывает исключение — throw new Exception($"Unable to extract file {file.FullName}", ex);
```

<a id="sym-14435"></a>

## GetPermissions

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 172 · method

```
GetPermissions(FileInfo fileInfo)
```

AST · строки 172–197

```
174 Объявляет — FileEntryFlags flags = FileEntryFlags.None;
175 Если (fileInfo.Attributes & FileAttributes.ReadOnly) != 0
177   Обновляет flags операцией |= с FileEntryFlags.ReadOnly
180 Если RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
182   Объявляет — int mode = FileUtils.GetFileMode_Linux(fileInfo.FullName);
183   Если (mode & ((1 << 0) | (1 << 3) | (1 << 6))) != 0
185     Обновляет flags операцией |= с FileEntryFlags.Executable
188 Иначе
188   Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
190     Объявляет — int mode = FileUtils.GetFileMode_Mac(fileInfo.FullName);
191     Если (mode & ((1 << 0) | (1 << 3) | (1 << 6))) != 0
193       Обновляет flags операцией |= с FileEntryFlags.Executable
196 Возвращает flags
```

<a id="sym-14436"></a>

## SetPermissions

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 204 · method

```
SetPermissions(FileInfo fileInfo, FileEntryFlags flags)
```

AST · строки 204–235

```
206 Если RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
208   Объявляет — int mode = FileUtils.GetFileMode_Linux(fileInfo.FullName);
210   Объявляет — int newMode = UpdateFileMode(mode, flags);
211   Если mode != newMode
213     Вызывает FileUtils.SetFileMode_Linux(fileInfo.FullName, (ushort)newMode)
214     Вызывает fileInfo.Refresh()
217 Иначе
217   Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
219     Объявляет — int mode = FileUtils.GetFileMode_Mac(fileInfo.FullName);
221     Объявляет — int newMode = UpdateFileMode(mode, flags);
222     Если mode != newMode
224       Вызывает FileUtils.SetFileMode_Mac(fileInfo.FullName, (ushort)newMode)
225       Вызывает fileInfo.Refresh()
229   Иначе
230     Если (flags & FileEntryFlags.ReadOnly) != 0
232       Записывает в fileInfo.IsReadOnly значение true
```

<a id="sym-14437"></a>

## UpdateFileMode

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 237 · method

```
UpdateFileMode(int mode, FileEntryFlags flags)
```

AST · строки 237–250

```
239 Если (flags & FileEntryFlags.ReadOnly) != 0
241   Объявляет — const int WriteMask = 0b_010_010_010;
242   Обновляет mode операцией &= с ~WriteMask
244 Если (flags & FileEntryFlags.Executable) != 0
246   Объявляет — const int ExecuteMask = 0b_001_001_001;
247   Обновляет mode операцией |= с ExecuteMask
249 Возвращает mode
```

<a id="sym-14438"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/FileEntry.cs, строка 253 · method

```
ToString()
```

AST · строки 253–253

```
253 Результат выражения — Name.ToString()
```

<a id="sym-14439"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/RedirectNode.cs, строка 41 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 41–45

```
43 Объявляет — IHashedBlobRef<T> handle = reader.ReadBlobRef<T>();
44 Возвращает new RedirectNode<T>(handle)
```

<a id="sym-14440"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Nodes/RedirectNode.cs, строка 48 · method

```
Write(IBlobWriter writer, RedirectNode<T> value, BlobSerializerOptions options)
```

AST · строки 48–52

```
50 Вызывает writer.WriteBlobRef(value.Target)
51 Возвращает s_blobType
```

<a id="sym-14441"></a>

## ObjectKey

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 36 · method

```
ObjectKey(string path)
```

Границы Ctags · строки 36–39

```
38 Пустое тело функции.
```

<a id="sym-14442"></a>

## ObjectKey

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 45 · method

```
ObjectKey(Utf8String path)
```

Границы Ctags · строки 45–79

```
47 Записывает в _path значение path
49 Если path.Length > 0
51   Если path[0] == '/' || path[^1] == '/'
53     Выбрасывает исключение — throw new FormatException($"Object locator '{path}' is invalid; locators may not start or end with a slash");
55   Цикл — for (int idx = 0; idx < path.Length; idx++)
57     Объявляет — byte character = path[idx];
58     Если !StringId.IsValidCharacter(character)
60       Если character >= 'A' && character <= 'Z'
64       Иначе
64         Если character == '+'
68         Иначе
68           Если path[idx] == '/' && path[idx - 1] != '/'
73           Иначе
74             Выбрасывает исключение — throw new FormatException($"Object locator '{path}' is invalid; character '{(char)path[idx]}' is not allowed");
```

<a id="sym-14443"></a>

## ObjectKey

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 86 · method

```
ObjectKey(Utf8String path, Validate validate)
```

Границы Ctags · строки 86–90

```
88 Записывает в _path значение path
89 Записывает в _ значение validate
```

<a id="sym-14444"></a>

## Sanitize

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 95 · method

```
Sanitize(Utf8String path)
```

AST · строки 95–115

```
97 Объявляет — byte[]? data = null;
98 Цикл — for (int idx = 0; idx < path.Length; idx++)
100   Объявляет — byte character = path[idx];
101   Если !StringId.IsValidCharacter(character) && character != '/'
103     Обновляет data операцией ??= с path.Memory.ToArray()
104     Если character >= 'A' && character <= 'Z'
106       Записывает в data[idx] значение (byte)('a' + (character - 'A'))
109     Иначе
110       Записывает в data[idx] значение (byte)'_'
114 Возвращает new ObjectKey((data == null) ? path : new Utf8String(data))
```

<a id="sym-14445"></a>

## IsValid

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 120 · method

```
IsValid()
```

AST · строки 120–120

```
120 Результат выражения — !_path.IsEmpty
```

<a id="sym-14446"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 126 · method

```
GetHashCode()
```

AST · строки 126–126

```
126 Результат выражения — _path.GetHashCode()
```

<a id="sym-14447"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 132 · method

```
ToString()
```

AST · строки 132–132

```
132 Результат выражения — _path.ToString()
```

<a id="sym-14448"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 135 · method

```
operator ==(ObjectKey left, ObjectKey right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-14449"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectKey.cs, строка 138 · method

```
operator !=(ObjectKey left, ObjectKey right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-14450"></a>

## FileObjectStore

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 32 · method

```
FileObjectStore(DirectoryReference baseDir, MemoryMappedFileCache mappedFileCache)
```

Границы Ctags · строки 32–38

```
34 Записывает в _baseDir значение baseDir
35 Записывает в _mappedFileCache значение mappedFileCache
37 Вызывает DirectoryReference.CreateDirectory(_baseDir)
```

<a id="sym-14451"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 46 · method

```
OpenAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken)
```

AST · строки 46–52

```
48 Операция — #pragma warning disable CA2000 // Dispose objects before losing scope
49 Объявляет — IReadOnlyMemoryOwner<byte> storageObject = await ReadAsync(key, offset, length, cancellationToken);
50 Возвращает storageObject.AsStream()
51 Операция — #pragma warning restore CA2000 // Dispose objects before losing scope
```

<a id="sym-14452"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 61 · method

```
Read(ObjectKey key, int offset, int? length)
```

AST · строки 61–65

```
63 Объявляет — FileReference file = GetBlobFile(key);
64 Возвращает _mappedFileCache.Read(file, offset, length)
```

<a id="sym-14453"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 68 · method

```
ReadAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 68–71

```
70 Возвращает Task.FromResult(Read(key, offset, length))
```

<a id="sym-14454"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 74 · method

```
WriteAsync(ObjectKey key, Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 74–101

```
76 Объявляет — FileReference finalLocation = GetBlobFile(key);
77 Вызывает DirectoryReference.CreateDirectory(finalLocation.Directory)
78 Объявляет — FileReference tempLocation = new($"{finalLocation}.tmp");
80 Область использования — using (Stream outputStream = FileReference.Open(tempLocation, FileMode.Create, FileAccess.Write, FileShare.Read))
82   Операция — await stream.CopyToAsync(outputStream, cancellationToken)
86 Защищённый блок — try
88   Вызывает FileReference.Move(tempLocation, finalLocation, true)
90   Обработчик исключения — catch // Already exists
92     Если FileReference.Exists(finalLocation)
94       Вызывает FileReference.Delete(tempLocation)
97     Иначе
98       Выбрасывает исключение — throw;
```

<a id="sym-14455"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 104 · method

```
ExistsAsync(ObjectKey key, CancellationToken cancellationToken)
```

AST · строки 104–108

```
106 Объявляет — FileReference location = GetBlobFile(key);
107 Возвращает Task.FromResult(FileReference.Exists(location))
```

<a id="sym-14456"></a>

## GetSizeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 111 · method

```
GetSizeAsync(ObjectKey key, CancellationToken cancellationToken)
```

AST · строки 111–122

```
113 Объявляет — FileInfo info = GetBlobFile(key).ToFileInfo();
114 Если info.Exists
116   Возвращает Task.FromResult<long>(info.Length)
119 Иначе
120   Возвращает Task.FromResult<long>(-1)
```

<a id="sym-14457"></a>

## Delete

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 128 · method

```
Delete(ObjectKey key)
```

AST · строки 128–132

```
130 Объявляет — FileReference location = GetBlobFile(key);
131 Вызывает _mappedFileCache.Delete(location)
```

<a id="sym-14458"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 135 · method

```
DeleteAsync(ObjectKey key, CancellationToken cancellationToken)
```

AST · строки 135–139

```
137 Вызывает Delete(key)
138 Возвращает Task.CompletedTask
```

<a id="sym-14459"></a>

## TryGetReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 142 · method

```
TryGetReadRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 142–142

```
142 Результат выражения — default
```

<a id="sym-14460"></a>

## TryGetWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 145 · method

```
TryGetWriteRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 145–145

```
145 Результат выражения — default
```

<a id="sym-14461"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 148 · method

```
GetStats(StorageStats stats)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-14462"></a>

## FileObjectStoreFactory

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 161 · method

```
FileObjectStoreFactory()
```

Границы Ctags · строки 161–164

```
163 Записывает в _mappedFileCache значение new MemoryMappedFileCache()
```

<a id="sym-14463"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/FileObjectStore.cs, строка 167 · method

```
Dispose()
```

AST · строки 167–168

```
168 Результат выражения — _mappedFileCache.Dispose()
```

<a id="sym-14464"></a>

## HttpObjectStore

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 28 · method

```
HttpObjectStore(Uri baseUrl, Func<HttpClient> createHttpClient)
```

Границы Ctags · строки 28–32

```
30 Записывает в _baseUrl значение baseUrl
31 Записывает в _createHttpClient значение createHttpClient
```

<a id="sym-14465"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 38 · method

```
DeleteAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 38–44

```
40 Объявляет — using HttpClient client = _createHttpClient();
42 Объявляет — using HttpResponseMessage response = await client.DeleteAsync(GetUri(key), cancellationToken);
43 Вызывает response.EnsureSuccessStatusCode()
```

<a id="sym-14466"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 47 · method

```
ExistsAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 47–54

```
49 Объявляет — using HttpClient client = _createHttpClient();
51 Объявляет — using HttpRequestMessage request = new(HttpMethod.Head, GetUri(key));
52 Объявляет — using HttpResponseMessage response = await client.SendAsync(request, cancellationToken);
53 Возвращает response.IsSuccessStatusCode
```

<a id="sym-14467"></a>

## GetSizeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 57 · method

```
GetSizeAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 57–72

```
59 Объявляет — using HttpClient client = _createHttpClient();
61 Объявляет — using HttpRequestMessage request = new(HttpMethod.Head, GetUri(key));
62 Объявляет — using HttpResponseMessage response = await client.SendAsync(request, cancellationToken);
64 Если response.IsSuccessStatusCode
66   Возвращает response.Content.Headers.ContentLength ?? throw new NotSupportedException("Missing Content-Length header")
69 Иначе
70   Возвращает -1
```

<a id="sym-14468"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 75 · method

```
GetStats(StorageStats stats)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-14469"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 80 · method

```
OpenAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 80–93

```
82 Объявляет — using HttpClient client = _createHttpClient();
84 Объявляет — using HttpRequestMessage request = new(HttpMethod.Get, GetUri(key));
85 Если offset > 0 || length != null
87   Записывает в request.Headers.Range значение new System.Net.Http.Headers.RangeHeaderValue(offset, length)
90 Объявляет — HttpResponseMessage response = await client.SendAsync(request, cancellationToken);
91 Объявляет — Stream stream = await response.Content.ReadAsStreamAsync(cancellationToken);
92 Возвращает stream.WrapOwnership(response)
```

<a id="sym-14470"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 96 · method

```
ReadAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 96–102

```
98 Объявляет — using Stream stream = await OpenAsync(key, offset, length, cancellationToken);
100 Объявляет — byte[] data = await stream.ReadAllBytesAsync(cancellationToken);
101 Возвращает ReadOnlyMemoryOwner.Create(data)
```

<a id="sym-14471"></a>

## TryGetReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 105 · method

```
TryGetReadRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 105–106

```
106 Результат выражения — new(GetUri(key))
```

<a id="sym-14472"></a>

## TryGetWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 109 · method

```
TryGetWriteRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 109–110

```
110 Результат выражения — new(GetUri(key))
```

<a id="sym-14473"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/HttpObjectStore.cs, строка 113 · method

```
WriteAsync(ObjectKey key, Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 113–122

```
115 Объявляет — using HttpClient client = _createHttpClient();
117 Объявляет — using HttpRequestMessage request = new(HttpMethod.Put, GetUri(key));
118 Записывает в request.Content значение new StreamContent(stream)
120 Объявляет — using HttpResponseMessage response = await client.SendAsync(request, cancellationToken);
121 Вызывает response.EnsureSuccessStatusCode()
```

<a id="sym-14474"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 29 · method

```
OpenAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken)
```

AST · строки 29–32

```
31 Возвращает Task.FromResult<Stream>(new ReadOnlyMemoryStream(GetData(key, offset, length)))
```

<a id="sym-14475"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 35 · method

```
ReadAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken)
```

AST · строки 35–38

```
37 Возвращает Task.FromResult(ReadOnlyMemoryOwner.Create(GetData(key, offset, length)))
```

<a id="sym-14476"></a>

## GetData

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 40 · method

```
GetData(ObjectKey key, int offset, int? length)
```

AST · строки 40–48

```
42 Объявляет — ReadOnlyMemory<byte> data = _keyToData[key].AsMemory(offset);
43 Если length != null && length.Value < data.Length
45   Записывает в data значение data.Slice(0, length.Value)
47 Возвращает data
```

<a id="sym-14477"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 51 · method

```
WriteAsync(ObjectKey key, Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 51–58

```
53 Область использования — using (MemoryStream buffer = new())
55   Операция — await stream.CopyToAsync(buffer, cancellationToken)
56   Записывает в _keyToData[key] значение buffer.ToArray()
```

<a id="sym-14478"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 61 · method

```
ExistsAsync(ObjectKey key, CancellationToken cancellationToken)
```

AST · строки 61–64

```
63 Возвращает Task.FromResult(_keyToData.ContainsKey(key))
```

<a id="sym-14479"></a>

## GetSizeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 67 · method

```
GetSizeAsync(ObjectKey key, CancellationToken cancellationToken)
```

AST · строки 67–78

```
69 Объявляет — byte[]? data;
70 Если _keyToData.TryGetValue(key, out data)
72   Возвращает Task.FromResult<long>(data.Length)
75 Иначе
76   Возвращает Task.FromResult<long>(-1)
```

<a id="sym-14480"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 81 · method

```
DeleteAsync(ObjectKey key, CancellationToken cancellationToken)
```

AST · строки 81–85

```
83 Вызывает _keyToData.TryRemove(key, out _)
84 Возвращает Task.CompletedTask
```

<a id="sym-14481"></a>

## TryGetReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 88 · method

```
TryGetReadRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 88–88

```
88 Результат выражения — default
```

<a id="sym-14482"></a>

## TryGetWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 91 · method

```
TryGetWriteRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 91–91

```
91 Результат выражения — default
```

<a id="sym-14483"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/MemoryObjectStore.cs, строка 94 · method

```
GetStats(StorageStats stats)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-14484"></a>

## PrefixedObjectStore

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 27 · method

```
PrefixedObjectStore(string prefix, IObjectStore inner)
```

Границы Ctags · строки 27–35

```
29 Операция — #pragma warning disable CA1308 // Use ToUpperInvariant()
30 Записывает в prefix значение prefix.TrimEnd('/').ToLowerInvariant()
31 Операция — #pragma warning restore CA1308
32 Записывает в _ значение new ObjectKey(prefix)
33 Записывает в _prefix значение new Utf8String($"{prefix}/")
34 Записывает в _inner значение inner
```

<a id="sym-14485"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 38 · method

```
DeleteAsync(ObjectKey locator, CancellationToken cancellationToken = default)
```

AST · строки 38–38

```
38 Результат выражения — _inner.DeleteAsync(GetKeyWithPrefix(locator), cancellationToken)
```

<a id="sym-14486"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 41 · method

```
ExistsAsync(ObjectKey locator, CancellationToken cancellationToken = default)
```

AST · строки 41–41

```
41 Результат выражения — _inner.ExistsAsync(GetKeyWithPrefix(locator), cancellationToken)
```

<a id="sym-14487"></a>

## GetSizeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 44 · method

```
GetSizeAsync(ObjectKey locator, CancellationToken cancellationToken = default)
```

AST · строки 44–44

```
44 Результат выражения — _inner.GetSizeAsync(GetKeyWithPrefix(locator), cancellationToken)
```

<a id="sym-14488"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 47 · method

```
OpenAsync(ObjectKey locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 47–47

```
47 Результат выражения — _inner.OpenAsync(GetKeyWithPrefix(locator), offset, length, cancellationToken)
```

<a id="sym-14489"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 50 · method

```
ReadAsync(ObjectKey locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 50–50

```
50 Результат выражения — _inner.ReadAsync(GetKeyWithPrefix(locator), offset, length, cancellationToken)
```

<a id="sym-14490"></a>

## TryGetReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 53 · method

```
TryGetReadRedirectAsync(ObjectKey locator, CancellationToken cancellationToken = default)
```

AST · строки 53–53

```
53 Результат выражения — _inner.TryGetReadRedirectAsync(GetKeyWithPrefix(locator), cancellationToken)
```

<a id="sym-14491"></a>

## TryGetWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 56 · method

```
TryGetWriteRedirectAsync(ObjectKey locator, CancellationToken cancellationToken = default)
```

AST · строки 56–56

```
56 Результат выражения — _inner.TryGetWriteRedirectAsync(GetKeyWithPrefix(locator), cancellationToken)
```

<a id="sym-14492"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ObjectStores/PrefixedObjectStore.cs, строка 59 · method

```
WriteAsync(ObjectKey locator, Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 59–59

```
59 Результат выражения — _inner.WriteAsync(GetKeyWithPrefix(locator), stream, cancellationToken)
```

<a id="sym-14493"></a>

## RefName

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 37 · method

```
RefName(string text)
```

Границы Ctags · строки 37–40

```
39 Пустое тело функции.
```

<a id="sym-14494"></a>

## RefName

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 46 · method

```
RefName(Utf8String text)
```

Границы Ctags · строки 46–50

```
48 Записывает в Text значение text
49 Вызывает ValidatePathArgument(text.Span, nameof(text))
```

<a id="sym-14495"></a>

## ValidatePathArgument

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 57 · method

```
ValidatePathArgument(ReadOnlySpan<byte> text, string argumentName)
```

AST · строки 57–102

```
59 Если text.Length == 0
61   Выбрасывает исключение — throw new ArgumentException("Ref names cannot be empty", argumentName);
63 Если text[^1] == '/'
65   Выбрасывает исключение — throw new ArgumentException($"{Encoding.UTF8.GetString(text)} is not a valid ref name (cannot start or end with a slash)", argumentName);
68 Объявляет — int lastSlashIdx = -1;
70 Цикл — for (int idx = 0; idx < text.Length; idx++)
72   Если text[idx] == '/'
74     Если lastSlashIdx == idx - 1
76       Выбрасывает исключение — throw new ArgumentException($"{Encoding.UTF8.GetString(text)} is not a valid ref name (leading and consecutive slashes are not permitted)", argumentName);
79     Иначе
80       Записывает в lastSlashIdx значение idx
83   Иначе
83     Если text[idx] == '.'
85       Если idx == 0 || text[idx - 1] == '/'
87         Выбрасывает исключение — throw new ArgumentException($"{Encoding.UTF8.GetString(text)} is not a valid ref name (path fragment cannot start with a period)", argumentName);
89       Если idx + 1 == text.Length || text[idx + 1] == '/'
91         Выбрасывает исключение — throw new ArgumentException($"{Encoding.UTF8.GetString(text)} is not a valid ref name (path fragment cannot end with a period)", argumentName);
95     Иначе
96       Если !IsValidChar(text[idx])
98         Выбрасывает исключение — throw new ArgumentException($"{Encoding.UTF8.GetString(text)} is not a valid ref name ('{(char)text[idx]}' is an invalid character)", argumentName);
```

<a id="sym-14496"></a>

## CreateValidCharsArray

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 106 · method

```
CreateValidCharsArray()
```

AST · строки 106–118

```
108 Объявляет — const string ValidChars = "0123456789abcdefghijklmnopqrstuvwxyz_/-+.";
110 Объявляет — uint[] validChars = new uint[256 / 8];
111 Цикл — for (int idx = 0; idx < ValidChars.Length; idx++)
113   Объявляет — int index = ValidChars[idx];
114   Обновляет validChars[index / 32] операцией |= с 1U << (index & 31)
117 Возвращает validChars
```

<a id="sym-14497"></a>

## IsValidChar

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 120 · method

```
IsValidChar(byte character)
```

AST · строки 120–123

```
122 Возвращает (s_validChars[character / 32] & (1U << (character & 31))) != 0
```

<a id="sym-14498"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 129 · method

```
GetHashCode()
```

AST · строки 129–129

```
129 Результат выражения — Text.GetHashCode()
```

<a id="sym-14499"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 138 · method

```
ToString()
```

AST · строки 138–138

```
138 Результат выражения — Text.ToString()
```

<a id="sym-14500"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 141 · method

```
operator ==(RefName lhs, RefName rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-14501"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 144 · method

```
operator !=(RefName lhs, RefName rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-14502"></a>

## operator <

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 147 · method

```
operator <(RefName lhs, RefName rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-14503"></a>

## operator >=

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 156 · method

```
operator >=(RefName lhs, RefName rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-14504"></a>

## operator RefName

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 162 · method

```
operator RefName(string name)
```

Комментарий исходника

```
<summary>
Construct a ref from a string
</summary>
<param name="name">Name of the ref</param>
```

<a id="sym-14505"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 171 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 171–171

```
171 Результат выражения — new(new Utf8String(reader.GetUtf8String().ToArray()))
```

<a id="sym-14506"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 174 · method

```
Write(Utf8JsonWriter writer, RefName value, JsonSerializerOptions options)
```

AST · строки 174–174

```
174 Результат выражения — writer.WriteStringValue(value.Text.Span)
```

<a id="sym-14507"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 204 · method

```
Write(CbWriter writer, RefName value)
```

AST · строки 204–204

```
204 Результат выражения — writer.WriteUtf8StringValue(value.Text)
```

<a id="sym-14508"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Horde/Storage/RefName.cs, строка 207 · method

```
WriteNamed(CbWriter writer, CbFieldName name, RefName value)
```

AST · строки 207–207

```
207 Результат выражения — writer.WriteUtf8String(name, value.Text)
```

<a id="sym-14509"></a>

## Item

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 28 · method

```
Item(ObjectKey key, long length)
```

Границы Ctags · строки 28–33

```
30 Записывает в Key значение key
31 Записывает в Length значение length
32 Записывает в ListNode значение new LinkedListNode<Item>(this)
```

<a id="sym-14510"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 42 · method

```
AddRef()
```

AST · строки 42–42

```
42 Результат выражения — Interlocked.Increment(ref _refCount)
```

<a id="sym-14511"></a>

## ReleaseAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 44 · method

```
ReleaseAsync()
```

AST · строки 44–50

```
46 Если Interlocked.Decrement(ref _refCount) == 0
48   Операция — await _readTask.DisposeAsync()
```

<a id="sym-14512"></a>

## ObjectStoreWrapper

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 63 · method

```
ObjectStoreWrapper(string keyPrefix, StorageBackendCache cacheStorage, IObjectStore inner)
```

Границы Ctags · строки 63–68

```
65 Записывает в _keyPrefix значение keyPrefix
66 Записывает в _cacheStorage значение cacheStorage
67 Записывает в _inner значение inner
```

<a id="sym-14513"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 70 · method

```
OpenAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 70–74

```
72 Объявляет — IReadOnlyMemoryOwner<byte> storageObject = await ReadAsync(key, offset, length, cancellationToken);
73 Возвращает storageObject.AsStream()
```

<a id="sym-14514"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 76 · method

```
ReadAsync(ObjectKey key, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 76–82

```
78 Операция — #pragma warning disable CA2000 // Dispose objects before losing scope
79 Объявляет — IReadOnlyMemoryOwner<byte> storageObject = await _cacheStorage.ReadAsync(new ObjectKey($"{_keyPrefix}{key}"), ctx => _inner.OpenAsync(key, ctx), cancellationToken);
80 Операция — #pragma warning restore CA2000 // Dispose objects before losing scope
81 Возвращает storageObject.Slice(offset, length)
```

<a id="sym-14515"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 84 · method

```
WriteAsync(ObjectKey key, Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 84–84

```
84 Результат выражения — _inner.WriteAsync(key, stream, cancellationToken)
```

<a id="sym-14516"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 85 · method

```
DeleteAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 85–85

```
85 Результат выражения — _inner.DeleteAsync(key, cancellationToken)
```

<a id="sym-14517"></a>

## ExistsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 86 · method

```
ExistsAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 86–86

```
86 Результат выражения — _inner.ExistsAsync(key, cancellationToken)
```

<a id="sym-14518"></a>

## GetSizeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 87 · method

```
GetSizeAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 87–87

```
87 Результат выражения — _inner.GetSizeAsync(key, cancellationToken)
```

<a id="sym-14519"></a>

## TryGetReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 88 · method

```
TryGetReadRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 88–88

```
88 Результат выражения — _inner.TryGetReadRedirectAsync(key, cancellationToken)
```

<a id="sym-14520"></a>

## TryGetWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 89 · method

```
TryGetWriteRedirectAsync(ObjectKey key, CancellationToken cancellationToken = default)
```

AST · строки 89–89

```
89 Результат выражения — _inner.TryGetWriteRedirectAsync(key, cancellationToken)
```

<a id="sym-14521"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 91 · method

```
GetStats(StorageStats stats)
```

AST · строки 91–95

```
93 Вызывает _inner.GetStats(stats)
94 Вызывает _cacheStorage.GetStats(stats)
```

<a id="sym-14522"></a>

## BackendWrapper

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 108 · method

```
BackendWrapper(string keyPrefix, StorageBackendCache cacheStorage, IStorageBackend inner)
```

Границы Ctags · строки 108–117

```
110 Записывает в _keyPrefix значение keyPrefix.TrimEnd('/')
111 Если _keyPrefix.Length > 0
113   Обновляет _keyPrefix операцией += с "/"
115 Записывает в _cacheStorage значение cacheStorage
116 Записывает в _inner значение inner
```

<a id="sym-14523"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 119 · method

```
OpenBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 119–123

```
121 Объявляет — IReadOnlyMemoryOwner<byte> storageObject = await ReadBlobAsync(locator, offset, length, cancellationToken);
122 Возвращает storageObject.AsStream()
```

<a id="sym-14524"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 125 · method

```
ReadBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 125–131

```
127 Операция — #pragma warning disable CA2000 // Dispose objects before losing scope
128 Объявляет — IReadOnlyMemoryOwner<byte> storageObject = await _cacheStorage.ReadAsync(new ObjectKey($"{_keyPrefix}{locator}{BlobExtension}"), ctx => _inner.OpenBlobAsync(locator, ctx), cancellationToken);
129 Операция — #pragma warning restore CA2000 // Dispose objects before losing scope
130 Возвращает storageObject.Slice(offset, length)
```

<a id="sym-14525"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 133 · method

```
WriteBlobAsync(Stream stream, IReadOnlyCollection<BlobLocator> imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 133–134

```
134 Результат выражения — _inner.WriteBlobAsync(stream, imports, prefix, cancellationToken)
```

<a id="sym-14526"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 136 · method

```
WriteBlobAsync(BlobLocator locator, Stream stream, IReadOnlyCollection<BlobLocator> imports, CancellationToken cancellationToken = default)
```

AST · строки 136–137

```
137 Результат выражения — _inner.WriteBlobAsync(locator, stream, imports, cancellationToken)
```

<a id="sym-14527"></a>

## TryGetBlobReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 139 · method

```
TryGetBlobReadRedirectAsync(BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 139–140

```
140 Результат выражения — _inner.TryGetBlobReadRedirectAsync(locator, cancellationToken)
```

<a id="sym-14528"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 142 · method

```
TryGetBlobWriteRedirectAsync(BlobLocator locator, IReadOnlyCollection<BlobLocator> imports, CancellationToken cancellationToken = default)
```

AST · строки 142–143

```
143 Результат выражения — _inner.TryGetBlobWriteRedirectAsync(locator, imports, cancellationToken)
```

<a id="sym-14529"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 145 · method

```
TryGetBlobWriteRedirectAsync(IReadOnlyCollection<BlobLocator> imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 145–146

```
146 Результат выражения — _inner.TryGetBlobWriteRedirectAsync(imports, prefix, cancellationToken)
```

<a id="sym-14530"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 148 · method

```
GetStats(StorageStats stats)
```

AST · строки 148–152

```
150 Вызывает _inner.GetStats(stats)
151 Вызывает _cacheStorage.GetStats(stats)
```

<a id="sym-14531"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 156 · method

```
FindAliasesAsync(string name, int? maxResults = null, CancellationToken cancellationToken = default)
```

AST · строки 156–157

```
157 Результат выражения — _inner.FindAliasesAsync(name, maxResults, cancellationToken)
```

<a id="sym-14532"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 163 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 163–164

```
164 Результат выражения — _inner.TryReadRefAsync(name, cacheTime, cancellationToken)
```

<a id="sym-14533"></a>

## UpdateMetadataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 168 · method

```
UpdateMetadataAsync(UpdateMetadataRequest request, CancellationToken cancellationToken = default)
```

AST · строки 168–169

```
169 Результат выражения — _inner.UpdateMetadataAsync(request, cancellationToken)
```

<a id="sym-14534"></a>

## GetLocators

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 192 · method

```
GetLocators()
```

AST · строки 192–202

```
194 Перебор — foreach (Item item in _items)
196   Объявляет — ObjectKey key = item.Key;
197   Если key.Path.ToString().EndsWith(BackendWrapper.BlobExtension, StringComparison.OrdinalIgnoreCase)
199     Передаёт управление итератору — yield return new BlobLocator(key.Path.Substring(0, key.Path.Length - BackendWrapper.BlobExtension.Length));
```

<a id="sym-14535"></a>

## StorageBackendCache

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 207 · method

```
StorageBackendCache()
```

Границы Ctags · строки 207–210

```
209 Пустое тело функции.
```

<a id="sym-14536"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 238 · method

```
Dispose()
```

AST · строки 238–245

```
240 Перебор — foreach (Item item in _items)
242   Вызывает _objectStore.Delete(item.Key)
244 Вызывает _memoryMappedFileCache.Dispose()
```

<a id="sym-14537"></a>

## CreateWrapper

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 252 · method

```
CreateWrapper(string keyPrefix, IObjectStore store)
```

AST · строки 252–255

```
254 Возвращает new ObjectStoreWrapper(keyPrefix, this, store)
```

<a id="sym-14538"></a>

## CreateWrapper

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 262 · method

```
CreateWrapper(string keyPrefix, IStorageBackend backend)
```

AST · строки 262–265

```
264 Возвращает new BackendWrapper(keyPrefix, this, backend)
```

<a id="sym-14539"></a>

## CreateWrapper

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 273 · method

```
CreateWrapper(string keyPrefix, IStorageBackend backend, StorageBackendCache? cache)
```

AST · строки 273–276

```
275 Возвращает cache?.CreateWrapper(keyPrefix, backend) ?? backend
```

<a id="sym-14540"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 279 · method

```
ReadAsync(ObjectKey key, Func<CancellationToken, Task<Stream>> createStreamAsync, CancellationToken cancellationToken = default)
```

AST · строки 279–312

```
281 Цикл — for (; ; )
283   Объявляет — PendingItem? pendingItem;
284   Под блокировкой — lock (_lockObject)
286     Объявляет — Item? item;
287     Если _keyToItem.TryGetValue(key, out item)
289       Вызывает _items.Remove(item.ListNode)
290       Вызывает _items.AddFirst(item.ListNode)
291       Возвращает _objectStore.Read(item.Key, 0, null)
294     Если !_keyToPendingItem.TryGetValue(key, out pendingItem)
296       Записывает в pendingItem значение new PendingItem(BackgroundTask.StartNew(x => ReadIntoCacheAsync(key, createStreamAsync, x)))
297       Вызывает _keyToPendingItem.Add(key, pendingItem)
300     Вызывает pendingItem.AddRef()
303   Защищённый блок — try
305     Операция — await pendingItem.WaitAsync(cancellationToken)
307   finally
309     Операция — await pendingItem.ReleaseAsync()
```

<a id="sym-14541"></a>

## ReadIntoCacheAsync

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 314 · method

```
ReadIntoCacheAsync(ObjectKey key, Func<CancellationToken, Task<Stream>> createStreamAsync, CancellationToken cancellationToken)
```

AST · строки 314–366

```
316 Объявляет — long openStartTicks = Stopwatch.GetTimestamp();
317 Объявляет — using Stream stream = await createStreamAsync(cancellationToken);
318 Объявляет — long totalLength = stream.Length;
319 Объявляет — long openFinishTicks = Stopwatch.GetTimestamp();
320 Вызывает Interlocked.Add(ref _fetchTimeTicks, openFinishTicks - openStartTicks)
322 Объявляет — long cleanStartTicks = openFinishTicks;
323 Под блокировкой — lock (_lockObject)
325   Обновляет _size операцией += с totalLength
327   Объявляет — LinkedListNode<Item>? lastNode = _items.Last;
328   Цикл с условием — while (_size > _maxSize && lastNode != null)
330     Объявляет — LinkedListNode<Item> node = lastNode;
331     Записывает в lastNode значение lastNode.Previous
333     Объявляет — Item item = node.Value;
334     Защищённый блок — try
336       Вызывает _objectStore.Delete(item.Key)
338       Вызывает _keyToItem.Remove(item.Key)
339       Вызывает _items.Remove(node)
341       Обновляет _size операцией -= с item.Length
342       Операция — _cleanCount++
344       Обработчик исключения — catch (Exception ex)
346         Вызывает _logger.LogDebug(ex, "Unable to delete cache item {Path}: {Message}", item.Key, ex.Message)
350 Объявляет — long cleanFinishTicks = Stopwatch.GetTimestamp();
351 Вызывает Interlocked.Add(ref _cleanTimeTicks, cleanFinishTicks - cleanStartTicks)
353 Объявляет — long writeStartTicks = cleanFinishTicks;
354 Операция — await _objectStore.WriteAsync(key, stream, cancellationToken: cancellationToken)
355 Под блокировкой — lock (_lockObject)
357   Объявляет — Item item = new(key, totalLength);
358   Вызывает _items.AddFirst(item.ListNode)
359   Вызывает _keyToItem.Add(key, item)
361   Вызывает _keyToPendingItem.Remove(key)
363 Вызывает Interlocked.Add(ref _fetchBytes, totalLength)
364 Объявляет — long writeFinishTicks = Stopwatch.GetTimestamp();
365 Вызывает Interlocked.Add(ref _writeTimeTicks, writeFinishTicks - writeStartTicks)
```

<a id="sym-14542"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/StorageBackendCache.cs, строка 371 · method

```
GetStats(StorageStats stats)
```

AST · строки 371–378

```
373 Вызывает stats.Add("backend.cache.clean_count", _cleanCount)
374 Вызывает stats.Add("backend.cache.fetch_time_ms", (_fetchTimeTicks * 1000) / Stopwatch.Frequency)
375 Вызывает stats.Add("backend.cache.clean_time_ms", (_cleanTimeTicks * 1000) / Stopwatch.Frequency)
376 Вызывает stats.Add("backend.cache.write_time_ms", (_writeTimeTicks * 1000) / Stopwatch.Frequency)
377 Вызывает stats.Add("backend.cache.fetch_bytes", _fetchBytes)
```

<a id="sym-14543"></a>

## StorageException

Source/Programs/Shared/EpicGames.Horde/Storage/StorageExceptions.cs, строка 15 · method

```
StorageException(string message)
```

Границы Ctags · строки 15–18

```
17 Пустое тело функции.
```

<a id="sym-14544"></a>

## StorageException

Source/Programs/Shared/EpicGames.Horde/Storage/StorageExceptions.cs, строка 23 · method

```
StorageException(string message, Exception? innerException)
```

Границы Ctags · строки 23–26

```
25 Пустое тело функции.
```

<a id="sym-14545"></a>

## ObjectNotFoundException

Source/Programs/Shared/EpicGames.Horde/Storage/StorageExceptions.cs, строка 42 · method

```
ObjectNotFoundException(ObjectKey key, Exception? innerException = null)
```

Границы Ctags · строки 42–45

```
44 Пустое тело функции.
```

<a id="sym-14546"></a>

## ObjectNotFoundException

Source/Programs/Shared/EpicGames.Horde/Storage/StorageExceptions.cs, строка 50 · method

```
ObjectNotFoundException(ObjectKey key, string message, Exception? innerException = null)
```

Границы Ctags · строки 50–54

```
53 Записывает в Key значение key
```

<a id="sym-14547"></a>

## RefNameNotFoundException

Source/Programs/Shared/EpicGames.Horde/Storage/StorageExceptions.cs, строка 71 · method

```
RefNameNotFoundException(RefName name)
```

Границы Ctags · строки 71–75

```
74 Записывает в Name значение name
```

<a id="sym-14548"></a>

## FindNodeResponse

Source/Programs/Shared/EpicGames.Horde/Storage/StorageMessages.cs, строка 55 · method

```
FindNodeResponse()
```

Границы Ctags · строки 55–58

```
57 Записывает в Data значение []
```

<a id="sym-14549"></a>

## FindNodeResponse

Source/Programs/Shared/EpicGames.Horde/Storage/StorageMessages.cs, строка 63 · method

```
FindNodeResponse(BlobLocator blob, int rank, byte[] data)
```

Границы Ctags · строки 63–68

```
65 Записывает в Blob значение blob
66 Записывает в Rank значение rank
67 Записывает в Data значение data
```

<a id="sym-14550"></a>

## WorkspaceException

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 29 · method

```
WorkspaceException(string message, Exception? innerException = null)
```

Границы Ctags · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-14551"></a>

## LayerState

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 93 · method

```
LayerState(WorkspaceLayerId id, LayerFlags flag)
```

Границы Ctags · строки 93–97

```
95 Записывает в Id значение id
96 Записывает в Flag значение flag
```

<a id="sym-14552"></a>

## LayerState

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 99 · method

```
LayerState(IMemoryReader reader)
```

Границы Ctags · строки 99–103

```
101 Записывает в Id значение new WorkspaceLayerId(new StringId(reader.ReadUtf8String()))
102 Записывает в Flag значение (LayerFlags)reader.ReadUnsignedVarInt()
```

<a id="sym-14553"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 105 · method

```
Write(IMemoryWriter writer)
```

AST · строки 105–109

```
107 Вызывает writer.WriteUtf8String(Id.Id.Text)
108 Вызывает writer.WriteUnsignedVarInt((ulong)Flag)
```

<a id="sym-14554"></a>

## FileStateImpl

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 119 · method

```
FileStateImpl(DirectoryState parent, string name, IoHash hash, LayerFlags layers)
```

Границы Ctags · строки 119–121

```
121 Пустое тело функции.
```

<a id="sym-14555"></a>

## FileStateImpl

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 123 · method

```
FileStateImpl(DirectoryState parent, IMemoryReader reader)
```

Границы Ctags · строки 123–125

```
125 Пустое тело функции.
```

<a id="sym-14556"></a>

## MoveTo

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 127 · method

```
MoveTo(DirectoryState newParent, string newName, LayerFlags newLayers)
```

AST · строки 127–136

```
129 Вызывает Unlink()
131 Записывает в Parent значение newParent
132 Записывает в Name значение newName
133 Записывает в Layers значение newLayers
135 Вызывает newParent.AddFileInternal(this)
```

<a id="sym-14557"></a>

## Unlink

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 138 · method

```
Unlink()
```

AST · строки 138–145

```
140 Если Parent != null
142   Вызывает Parent._files.Remove(Name)
143   Записывает в Parent значение null!
```

<a id="sym-14558"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 200 · method

```
Write(IMemoryWriter writer)
```

AST · строки 200–222

```
202 Вызывает writer.WriteString(Name)
204 Вызывает writer.WriteUnsignedVarInt(_directories.Count)
205 Перебор — foreach (DirectoryState directory in _directories.Values)
207   Вызывает directory.Write(writer)
210 Вызывает writer.WriteUnsignedVarInt(_files.Count)
211 Перебор — foreach (FileState file in _files.Values)
213   Вызывает file.Write(writer)
216 Вызывает writer.WriteUnsignedVarInt((ulong)Layers)
218 Если (Layers & LayerFlags.Pending) != 0
220   Вызывает writer.WriteUnsignedVarInt((ulong)Pending)
```

<a id="sym-14559"></a>

## SetPendingAction

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 224 · method

```
SetPendingAction(PendingFlags pending)
```

AST · строки 224–238

```
226 Обновляет _pendingFlags операцией |= с pending
227 Вызывает MarkAsDirty()
229 Перебор — foreach (DirectoryState subDirState in Directories)
231   Вызывает subDirState.SetPendingAction(pending)
234 Перебор — foreach (FileState fileState in Files)
236   Вызывает fileState.SetPendingAction(pending)
```

<a id="sym-14560"></a>

## ClearPendingActions

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 240 · method

```
ClearPendingActions()
```

AST · строки 240–257

```
242 Перебор — foreach (DirectoryState subDirState in Directories)
244   Если (subDirState.Layers & LayerFlags.Pending) != 0
246     Вызывает subDirState.ClearPendingActions()
250 Перебор — foreach (FileState fileState in Files)
252   Записывает в fileState.Pending значение PendingFlags.None
255 Записывает в _pendingFlags значение PendingFlags.None
256 Обновляет Layers операцией &= с ~LayerFlags.Pending
```

<a id="sym-14561"></a>

## MarkAsDirty

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 259 · method

```
MarkAsDirty()
```

AST · строки 259–272

```
261 Цикл — for (DirectoryState? dirState = this; dirState != null; dirState = dirState.Parent)
263   Если (dirState.Layers & LayerFlags.Pending) != 0
265     Обновляет dirState.Layers операцией &= с ~LayerFlags.Pending
268   Иначе
269     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-14562"></a>

## AddFile

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 274 · method

```
AddFile(string name, IoHash hash, LayerFlags layers)
```

AST · строки 274–279

```
276 Объявляет — FileState fileState = new FileStateImpl(this, name, hash, layers);
277 Вызывает AddFileInternal(fileState)
278 Возвращает fileState
```

<a id="sym-14563"></a>

## AddFileInternal

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 281 · method

```
AddFileInternal(FileState fileState)
```

AST · строки 281–291

```
283 Если _directories.TryGetValue(fileState.Name, out DirectoryState? existingDir)
285   Выбрасывает исключение — throw new WorkspaceException($"Directory {existingDir.GetPath()} already exists; cannot replace with file");
287 Если !_files.TryAdd(fileState.Name, fileState)
289   Выбрасывает исключение — throw new WorkspaceException($"File {fileState.Name} already exists");
```

<a id="sym-14564"></a>

## ContainsFile

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 293 · method

```
ContainsFile(string name)
```

AST · строки 293–294

```
294 Результат выражения — _files.ContainsKey(name)
```

<a id="sym-14565"></a>

## TryGetFileCaseSensitive

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 296 · method

```
TryGetFileCaseSensitive(string name, [NotNullWhen(true)] out FileState? fileState)
```

AST · строки 296–297

```
297 Результат выражения — _files.TryGetValue(name, out fileState) && name.Equals(fileState.Name, StringComparison.Ordinal)
```

<a id="sym-14566"></a>

## TryGetFileCaseInsensitive

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 299 · method

```
TryGetFileCaseInsensitive(string name, [NotNullWhen(true)] out FileState? fileState)
```

AST · строки 299–300

```
300 Результат выражения — _files.TryGetValue(name, out fileState)
```

<a id="sym-14567"></a>

## FindDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 302 · method

```
FindDirectory(string name)
```

AST · строки 302–306

```
304 Вызывает _directories.TryGetValue(name, out DirectoryState? state)
305 Возвращает state
```

<a id="sym-14568"></a>

## TryGetDirectoryCaseInsensitive

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 308 · method

```
TryGetDirectoryCaseInsensitive(string name, [NotNullWhen(true)] out DirectoryState? directoryState)
```

AST · строки 308–309

```
309 Результат выражения — _directories.TryGetValue(name, out directoryState)
```

<a id="sym-14569"></a>

## TryGetDirectoryCaseSensitive

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 311 · method

```
TryGetDirectoryCaseSensitive(string name, [NotNullWhen(true)] out DirectoryState? directoryState)
```

AST · строки 311–323

```
313 Если _directories.TryGetValue(name, out DirectoryState? tempDirectoryState) && tempDirectoryState.Name.Equals(name, StringComparison.Ordinal)
315   Записывает в directoryState значение tempDirectoryState
316   Возвращает true
319 Иначе
320   Записывает в directoryState значение null
321   Возвращает false
```

<a id="sym-14570"></a>

## AddDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 325 · method

```
AddDirectory(string name, LayerFlags layer)
```

AST · строки 325–330

```
327 Объявляет — DirectoryState dirState = new(this, name) { Layers = layer };
328 Вызывает _directories.Add(name, dirState)
329 Возвращает dirState
```

<a id="sym-14571"></a>

## FindOrAddDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 332 · method

```
FindOrAddDirectory(string name, LayerFlags layer)
```

AST · строки 332–344

```
334 Объявляет — DirectoryState? dirState;
335 Если TryGetDirectoryCaseSensitive(name, out dirState)
337   Обновляет dirState.Layers операцией |= с layer
338   Возвращает dirState
341 Иначе
342   Возвращает AddDirectory(name, layer)
```

<a id="sym-14572"></a>

## Unlink

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 346 · method

```
Unlink()
```

AST · строки 346–350

```
348 Вызывает Parent?._directories.Remove(Name)
349 Записывает в Parent значение null
```

<a id="sym-14573"></a>

## GetPath

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 352 · method

```
GetPath()
```

AST · строки 352–357

```
354 Объявляет — StringBuilder builder = new();
355 Вызывает AppendPath(builder)
356 Возвращает builder.ToString()
```

<a id="sym-14574"></a>

## GetChildPath

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 359 · method

```
GetChildPath(string name)
```

AST · строки 359–365

```
361 Объявляет — StringBuilder builder = new();
362 Вызывает AppendPath(builder)
363 Вызывает AppendChildPath(builder, name)
364 Возвращает builder.ToString()
```

<a id="sym-14575"></a>

## AppendPath

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 367 · method

```
AppendPath(StringBuilder builder)
```

AST · строки 367–371

```
369 Вызывает Parent?.AppendPath(builder)
370 Вызывает AppendChildPath(builder, Name)
```

<a id="sym-14576"></a>

## AppendChildPath

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 373 · method

```
AppendChildPath(StringBuilder builder, string name)
```

AST · строки 373–383

```
375 Если name.Length > 0
377   Если builder.Length > 0 && builder[^1] != Path.DirectorySeparatorChar
379     Вызывает builder.Append(Path.DirectorySeparatorChar)
381   Вызывает builder.Append(name)
```

<a id="sym-14577"></a>

## GetDirectoryReference

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 385 · method

```
GetDirectoryReference(DirectoryReference baseDir)
```

AST · строки 385–390

```
387 Объявляет — StringBuilder builder = new(baseDir.FullName);
388 Вызывает AppendPath(builder)
389 Возвращает new DirectoryReference(builder.ToString(), DirectoryReference.Sanitize.None)
```

<a id="sym-14578"></a>

## FileState

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 405 · method

```
FileState(DirectoryState parent, string name, IoHash hash, LayerFlags layers)
```

Границы Ctags · строки 405–411

```
407 Записывает в Parent значение parent
408 Записывает в Name значение name
409 Записывает в Hash значение hash
410 Записывает в Layers значение layers
```

<a id="sym-14579"></a>

## FileState

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 413 · method

```
FileState(DirectoryState parent, IMemoryReader reader)
```

Границы Ctags · строки 413–426

```
415 Записывает в Parent значение parent
416 Записывает в Name значение reader.ReadString()
417 Записывает в Length значение (long)reader.ReadUnsignedVarInt()
418 Записывает в LastModifiedTimeUtc значение reader.ReadInt64()
419 Записывает в Hash значение reader.ReadIoHash()
420 Записывает в Layers значение (LayerFlags)reader.ReadUnsignedVarInt()
422 Если (Layers & LayerFlags.Pending) != 0
424   Записывает в Pending значение (PendingFlags)reader.ReadUnsignedVarInt()
```

<a id="sym-14580"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 428 · method

```
Write(IMemoryWriter writer)
```

AST · строки 428–441

```
430 Вызывает Debug.Assert(Hash != IoHash.Zero)
431 Вызывает writer.WriteString(Name)
432 Вызывает writer.WriteUnsignedVarInt((ulong)Length)
433 Вызывает writer.WriteInt64(LastModifiedTimeUtc)
434 Вызывает writer.WriteIoHash(Hash)
435 Вызывает writer.WriteUnsignedVarInt((ulong)Layers)
437 Если (Layers & LayerFlags.Pending) != 0
439   Вызывает writer.WriteUnsignedVarInt((ulong)Pending)
```

<a id="sym-14581"></a>

## SetPendingAction

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 443 · method

```
SetPendingAction(PendingFlags pending)
```

AST · строки 443–447

```
445 Обновляет Pending операцией |= с pending
446 Вызывает MarkAsDirty()
```

<a id="sym-14582"></a>

## MarkAsDirty

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 449 · method

```
MarkAsDirty()
```

AST · строки 449–453

```
451 Обновляет Layers операцией |= с LayerFlags.Pending
452 Вызывает Parent.MarkAsDirty()
```

<a id="sym-14583"></a>

## MoveTo

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 458 · method

```
MoveTo(DirectoryState newParent, string newName, LayerFlags newLayers)
```

Явное объявление · строки 458–458

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14584"></a>

## Unlink

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 460 · method

```
Unlink()
```

Явное объявление · строки 460–460

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14585"></a>

## Update

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 465 · method

```
Update(FileInfo fileInfo)
```

AST · строки 465–469

```
467 Записывает в Length значение fileInfo.Length
468 Записывает в LastModifiedTimeUtc значение fileInfo.LastWriteTimeUtc.Ticks
```

<a id="sym-14586"></a>

## GetPath

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 471 · method

```
GetPath()
```

AST · строки 471–476

```
473 Объявляет — StringBuilder builder = new();
474 Вызывает AppendPath(builder)
475 Возвращает builder.ToString()
```

<a id="sym-14587"></a>

## AppendPath

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 478 · method

```
AppendPath(StringBuilder builder)
```

AST · строки 478–488

```
480 Вызывает Parent.AppendPath(builder)
482 Если builder.Length > 0 && builder[^1] != Path.DirectorySeparatorChar
484   Вызывает builder.Append(Path.DirectorySeparatorChar)
487 Вызывает builder.Append(Name)
```

<a id="sym-14588"></a>

## HashInfo

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 503 · method

```
HashInfo(IoHash hash, long length)
```

Границы Ctags · строки 503–507

```
505 Записывает в Hash значение hash
506 Записывает в Length значение length
```

<a id="sym-14589"></a>

## AddChunk

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 509 · method

```
AddChunk(ChunkInfo chunk)
```

AST · строки 509–515

```
511 Если chunk.Length != chunk.WithinHashInfo.Length && !Chunks.Contains(chunk)
513   Вызывает Chunks.Add(chunk)
```

<a id="sym-14590"></a>

## ChunkInfo

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 520 · method

```
ChunkInfo(HashInfo WithinHashInfo, long Offset, long Length)
```

Границы Ctags · строки 520–536

```
522 Вложенное определение — public static ChunkInfo Read(IMemoryReader reader, HashInfo[] hashes)
530 Вложенное определение — public void Write(IMemoryWriter writer)
```

<a id="sym-14591"></a>

## Workspace

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 572 · method

```
Workspace(DirectoryReference rootDir, FileReference stateFile, IMemoryReader? reader, ILogger logger)
```

Границы Ctags · строки 572–590

```
574 Записывает в _rootDir значение rootDir
575 Записывает в _stateFile значение stateFile
577 Если reader == null
579   Записывает в _rootDirState значение new DirectoryState(null, String.Empty)
582 Иначе
583   Записывает в _rootDirState значение new DirectoryState(null, reader)
584   Вызывает Read(reader)
587 Записывает в _hordeDirState значение _rootDirState.FindOrAddDirectory(HordeDirName, LayerFlags.Cache)
588 Записывает в _cacheDirState значение _hordeDirState.FindOrAddDirectory(CacheDirName, LayerFlags.Cache)
589 Записывает в _logger значение logger
```

<a id="sym-14592"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 599 · method

```
CreateAsync(DirectoryReference rootDir, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 599–614

```
601 Объявляет — FileReference stateFile = FileReference.Combine(rootDir, HordeDirName, StateFileName);
603 Объявляет — using FileStream? stream = FileTransaction.OpenRead(stateFile);
604 Если stream != null
606   Выбрасывает исключение — throw new WorkspaceException($"Workspace already exists in {rootDir}; use Open instead.");
609 Объявляет — Workspace workspace = new(rootDir, stateFile, null, logger);
610 Вызывает DirectoryReference.CreateDirectory(workspace.GetDirectoryReference(workspace._cacheDirState))
611 Операция — await workspace.SaveAsync(cancellationToken)
613 Возвращает workspace
```

<a id="sym-14593"></a>

## CreateOrOpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 623 · method

```
CreateOrOpenAsync(DirectoryReference rootDir, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 623–628

```
625 Объявляет — Workspace? workspace = await TryOpenAsync(rootDir, logger, cancellationToken);
626 Обновляет workspace операцией ??= с await CreateAsync(rootDir, logger, cancellationToken)
627 Возвращает workspace
```

<a id="sym-14594"></a>

## TryOpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 637 · method

```
TryOpenAsync(DirectoryReference currentDir, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 637–653

```
639 Объявляет — FileReference stateFile = FileReference.Combine(currentDir, HordeDirName, StateFileName);
640 Область использования — using (FileStream? stream = FileTransaction.OpenRead(stateFile))
642   Если stream != null
644     Объявляет — byte[] data = await stream.ReadAllBytesAsync(cancellationToken);
646     Объявляет — MemoryReader reader = new(data);
647     Объявляет — Workspace workspace = new(currentDir, stateFile, reader, logger);
649     Возвращает workspace
652 Возвращает null
```

<a id="sym-14595"></a>

## TryFindAndOpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 662 · method

```
TryFindAndOpenAsync(DirectoryReference currentDir, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 662–673

```
664 Цикл — for (DirectoryReference? testDir = currentDir; testDir != null; testDir = testDir.ParentDirectory)
666   Объявляет — Workspace? workspace = await TryOpenAsync(testDir, logger, cancellationToken);
667   Если workspace != null
669     Возвращает workspace
672 Возвращает null
```

<a id="sym-14596"></a>

## SaveAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 679 · method

```
SaveAsync(CancellationToken cancellationToken)
```

AST · строки 679–692

```
681 Вызывает DirectoryReference.CreateDirectory(_stateFile.Directory)
683 Область использования — using (FileTransactionStream stream = FileTransaction.OpenWrite(_stateFile))
685   Область использования — using (ChunkedMemoryWriter writer = new(64 * 1024))
687     Вызывает Write(writer)
688     Операция — await writer.CopyToAsync(stream, cancellationToken)
690   Вызывает stream.CompleteTransaction()
```

<a id="sym-14597"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 694 · method

```
Read(IMemoryReader reader)
```

AST · строки 694–720

```
696 Вызывает reader.ReadList(_customLayers, () => new LayerState(reader))
699 Объявляет — int numHashes = reader.ReadInt32();
700 Объявляет — HashInfo[] hashInfoArray = new HashInfo[numHashes];
702 Вызывает _hashes.Clear()
703 Вызывает _hashes.EnsureCapacity(numHashes)
705 Цикл — for (int idx = 0; idx < numHashes; idx++)
707   Объявляет — IoHash hash = reader.ReadIoHash();
708   Объявляет — long length = (long)reader.ReadUnsignedVarInt();
709   Записывает в hashInfoArray[idx] значение new HashInfo(hash, length)
710   Вызывает _hashes.Add(hash, hashInfoArray[idx])
712 Цикл — for (int idx = 0; idx < numHashes; idx++)
714   Объявляет — HashInfo hashInfo = hashInfoArray[idx];
715   Вызывает reader.ReadList(hashInfoArray[idx].Chunks, () => ChunkInfo.Read(reader, hashInfoArray))
719 Вызывает AddDirToHashLookup(_rootDirState)
```

<a id="sym-14598"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 722 · method

```
Write(IMemoryWriter writer)
```

AST · строки 722–743

```
724 Вызывает RemoveUnusedHashInfoObjects()
726 Вызывает _rootDirState.Write(writer)
727 Вызывает writer.WriteList(_customLayers, x => x.Write(writer))
730 Вызывает writer.WriteInt32(_hashes.Count)
732 Объявляет — int nextIndex = 0;
733 Перебор — foreach (HashInfo hashInfo in _hashes.Values)
735   Вызывает writer.WriteIoHash(hashInfo.Hash)
736   Вызывает writer.WriteUnsignedVarInt((ulong)hashInfo.Length)
737   Записывает в hashInfo.Index значение nextIndex++
739 Перебор — foreach (HashInfo hashInfo in _hashes.Values)
741   Вызывает writer.WriteList(hashInfo.Chunks, x => x.Write(writer))
```

<a id="sym-14599"></a>

## RemoveUnusedHashInfoObjects

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 745 · method

```
RemoveUnusedHashInfoObjects()
```

AST · строки 745–775

```
747 Объявляет — const int UnknownIndex = 0;
748 Объявляет — const int ReferencedIndex = 1;
749 Объявляет — const int UnreferencedIndex = 2;
751 Вложенное определение — static bool IsReferenced(HashInfo hashInfo)
761 Объявляет — List<HashInfo> hashes = [.. _hashes.Values];
762 Перебор — foreach (HashInfo hashInfo in hashes)
764   Записывает в hashInfo.Index значение (hashInfo.Files.Count > 0) ? ReferencedIndex : UnknownIndex
767 Вызывает _hashes.Clear()
768 Перебор — foreach (HashInfo hashInfo in hashes)
770   Если IsReferenced(hashInfo)
772     Вызывает _hashes.Add(hashInfo.Hash, hashInfo)
```

<a id="sym-14600"></a>

## AddLayer

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 783 · method

```
AddLayer(WorkspaceLayerId id)
```

AST · строки 783–800

```
785 Если id != WorkspaceLayerId.Default && !_customLayers.Any(x => x.Id == id)
787   Объявляет — ulong flags = ((ulong)LayerFlags.Default - 1) | (ulong)LayerFlags.Default;
788   Цикл — for (int idx = 0; idx < _customLayers.Count; idx++)
790     Обновляет flags операцией |= с (ulong)_customLayers[idx].Flag
792   Если flags == ~0UL
794     Выбрасывает исключение — throw new WorkspaceException("Maximum number of layers reached");
797   Объявляет — LayerFlags nextFlag = (LayerFlags)((flags + 1) & ~flags);
798   Вызывает _customLayers.Add(new LayerState(id, nextFlag))
```

<a id="sym-14601"></a>

## RemoveLayer

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 806 · method

```
RemoveLayer(WorkspaceLayerId layerId)
```

AST · строки 806–818

```
808 Объявляет — int layerIdx = _customLayers.FindIndex(x => x.Id == layerId);
809 Если layerIdx >= 0
811   Объявляет — LayerState layer = _customLayers[layerIdx];
812   Если (_rootDirState.Layers & layer.Flag) != 0
814     Выбрасывает исключение — throw new WorkspaceException($"Workspace still contains files for layer {layerId}");
816   Вызывает _customLayers.RemoveAt(layerIdx)
```

<a id="sym-14602"></a>

## GetLayerNames

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 821 · method

```
GetLayerNames(LayerFlags layers)
```

AST · строки 821–833

```
823 Объявляет — List<string> names = [];
824 Цикл с условием — while (layers != 0)
826   Объявляет — LayerFlags layer = (layers & ~(layers - 1));
827   Объявляет — LayerState? layerState = _customLayers.FirstOrDefault(x => x.Flag == layer);
828   Операция — #pragma warning disable CA1308 // Normalize strings to uppercase
829   Вызывает names.Add(layerState?.Id.ToString() ?? $"{layer}".ToLowerInvariant())
830   Операция — #pragma warning restore CA1308 // Normalize strings to uppercase
832 Возвращает names
```

<a id="sym-14603"></a>

## GetLayerFlag

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 836 · method

```
GetLayerFlag(WorkspaceLayerId id)
```

AST · строки 836–850

```
838 Если id == WorkspaceLayerId.Default
840   Возвращает LayerFlags.Default
843 Объявляет — LayerState? customLayer = _customLayers.FirstOrDefault(x => x.Id == id);
844 Если customLayer == null
846   Выбрасывает исключение — throw new WorkspaceException($"Layer '{id}' does not exist");
849 Возвращает customLayer.Flag
```

<a id="sym-14604"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 862 · method

```
AddAsync(WorkspaceLayerId layerId, List<FileInfo> files, CancellationToken cancellationToken = default)
```

AST · строки 862–879

```
864 Объявляет — LayerFlags layer = GetLayerFlag(layerId);
866 Область использования — await using (AsyncPipeline pipeline = new(cancellationToken))
868   Объявляет — using SemaphoreSlim semaphore = new(1);
869   Объявляет — ParallelBuzHashChunker chunker = new(pipeline, LeafChunkedDataNodeOptions.Default);
871   Записывает в _ значение pipeline.AddTask(token => EnumerateFilesToAddAsync(layer, files, semaphore, chunker.SourceWriter, token))
872   Записывает в _ значение pipeline.AddTask(chunker.OutputReader, (output, token) => RegisterChunksAsync(output, layer, semaphore, token))
874   Операция — await pipeline.WaitForCompletionAsync()
877 Вызывает RemoveUnusedHashInfoObjects()
878 Операция — await SaveAsync(cancellationToken)
```

<a id="sym-14605"></a>

## EnumerateFilesToAddAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 881 · method

```
EnumerateFilesToAddAsync(LayerFlags layer, List<FileInfo> files, SemaphoreSlim semaphore, ChannelWriter<ChunkerSource> chunkerSourceWriter, CancellationToken cancellationToken)
```

AST · строки 881–909

```
883 Перебор — foreach (FileInfo file in files)
885   Вызывает cancellationToken.ThrowIfCancellationRequested()
887   Объявляет — string[] fragments = new FileReference(file).MakeRelativeTo(_rootDir).Split(Path.DirectorySeparatorChar);
889   Объявляет — DirectoryState dirState = _rootDirState;
890   Область использования — using (IDisposable semaLock = await semaphore.WaitDisposableAsync(cancellationToken))
892     Цикл — for (int idx = 0; idx < fragments.Length - 1; idx++)
894       Записывает в dirState значение dirState.FindOrAddDirectory(fragments[idx], layer)
897     Объявляет — string fileName = fragments[fragments.Length - 1];
898     Если dirState.TryGetFileCaseSensitive(fileName, out FileState? fileState)
900       Обновляет fileState.Layers операцией |= с layer
901       Переходит к следующей итерации — continue;
905   Объявляет — FileToAdd fileToAdd = new(dirState, file);
906   Операция — await chunkerSourceWriter.WriteAsync(new FileChunkerSource(file, fileToAdd), cancellationToken)
908 Вызывает chunkerSourceWriter.Complete()
```

<a id="sym-14606"></a>

## ForgetAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 921 · method

```
ForgetAsync(WorkspaceLayerId layerId, FileFilter filter, CancellationToken cancellationToken)
```

AST · строки 921–926

```
923 Объявляет — LayerFlags layer = GetLayerFlag(layerId);
924 Вызывает ForgetMatchingFiles(layer, _rootDirState, "/", filter)
925 Операция — await SaveAsync(cancellationToken)
```

<a id="sym-14607"></a>

## ForgetMatchingFiles

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 928 · method

```
ForgetMatchingFiles(LayerFlags layer, DirectoryState dirState, string namePrefix, FileFilter filter)
```

AST · строки 928–981

```
930 Объявляет — List<FileState> removeFiles = [];
931 Перебор — foreach (FileState nextFile in dirState.Files)
933   Если (nextFile.Layers & layer) != 0
935     Объявляет — string fileName = namePrefix + nextFile.Name;
936     Если filter.Matches(fileName)
938       Обновляет nextFile.Layers операцией ^= с layer
939       Если nextFile.Layers == 0
941         Вызывает removeFiles.Add(nextFile)
947 Объявляет — List<DirectoryState> removeDirectories = [];
948 Перебор — foreach (DirectoryState nextDirectory in dirState.Directories)
950   Если (nextDirectory.Layers & layer) != 0
952     Объявляет — string nextNamePrefix = namePrefix + nextDirectory.Name;
953     Если filter.Matches(nextNamePrefix)
955       Обновляет nextDirectory.Layers операцией ^= с layer
956       Если nextDirectory.Layers == 0
958         Вызывает removeDirectories.Add(nextDirectory)
961     Иначе
961       Если filter.PossiblyMatches(nextNamePrefix)
963         Вызывает ForgetMatchingFiles(layer, nextDirectory, nextNamePrefix + "/", filter)
968 Перебор — foreach (FileState removeFile in removeFiles)
970   Вызывает _logger.LogInformation("Forgetting {Path}", removeFile.GetPath())
971   Вызывает RemoveFileFromHashLookup(removeFile)
972   Вызывает removeFile.Unlink()
975 Перебор — foreach (DirectoryState removeDirectory in removeDirectories)
977   Вызывает _logger.LogInformation("Forgetting {Path}", removeDirectory.GetPath())
978   Вызывает RemoveDirectoryFromHashLookup(removeDirectory)
979   Вызывает removeDirectory.Unlink()
```

<a id="sym-14608"></a>

## CleanVisitor

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 987 · method

```
CleanVisitor(ILogger logger)
```

Явное объявление · строки 987–987

```
987 Первичный конструктор типа CleanVisitor. При создании экземпляра передаются параметры (ILogger logger). Вид объявления — class_declaration.
```

<a id="sym-14609"></a>

## DirectoryToSync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1063 · method

```
DirectoryToSync(string name)
```

Явное объявление · строки 1063–1063

```
1063 Первичный конструктор типа DirectoryToSync. При создании экземпляра передаются параметры (string name). Вид объявления — class_declaration.
```

<a id="sym-14610"></a>

## FileToSync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1077 · method

```
FileToSync(FileEntry entry)
```

Границы Ctags с фрагментами · строки 1077–1089

```
1079 Объявляет — public FileEntry Entry => entry;
1080 Объявляет — public string Name => Entry.Name;
1081 Объявляет — public FileState? State
1081 Фрагмент с неоднозначным синтаксисом — get
1081 Операция — ;
1081 Фрагмент с неоднозначным синтаксисом — set
1081 Операция — ;
1083 Объявляет — public HashInfo? CopyFrom
1083 Фрагмент с неоднозначным синтаксисом — get
1083 Операция — ;
1083 Фрагмент с неоднозначным синтаксисом — set
1083 Операция — ;
1084 Объявляет — public FileState? MoveFrom
1084 Фрагмент с неоднозначным синтаксисом — get
1084 Операция — ;
1084 Фрагмент с неоднозначным синтаксисом — set
1084 Операция — ;
1085 Объявляет — public List<LeafChunkedDataNodeRef>? Chunks
1085 Фрагмент с неоднозначным синтаксисом — get
1085 Операция — ;
1085 Фрагмент с неоднозначным синтаксисом — set
1085 Операция — ;
1086 Объявляет — public OutputFile? OutputFile
1086 Фрагмент с неоднозначным синтаксисом — get
1086 Операция — ;
1086 Фрагмент с неоднозначным синтаксисом — set
1086 Операция — ;
1088 Объявляет — public bool Complete
1088 Фрагмент с неоднозначным синтаксисом — get
1088 Операция — ;
1088 Фрагмент с неоднозначным синтаксисом — set
1088 Операция — ;
```

<a id="sym-14611"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1100 · method

```
SyncAsync(WorkspaceLayerId layerId, string? basePath, IBlobRef<DirectoryNode>? contents, ExtractOptions? options = null, WorkspaceSyncStats? stats = null, CancellationToken cancellationToken = default)
```

AST · строки 1100–1128

```
1102 Записывает в basePath значение basePath?.Replace('\\', '/').Trim('/') ?? String.Empty
1104 Объявляет — await using IBlobWriter writer = new MemoryBlobWriter(BlobSerializerOptions.Default);
1105 Если basePath.Length > 0 && contents != null
1107   Объявляет — using BlobData blobData = await contents.ReadBlobDataAsync(cancellationToken);
1109   Объявляет — IoHash hash = IoHash.Compute(blobData.Data.Span);
1110   Объявляет — IHashedBlobRef<DirectoryNode> hashedContents = HashedBlobRef.Create<DirectoryNode>(hash, contents);
1112   Объявляет — DirectoryNode current = await contents.ReadBlobAsync(cancellationToken);
1113   Перебор — foreach (string fragment in basePath.Split('/').Reverse())
1115     Объявляет — DirectoryNode next = new();
1117     Объявляет — DirectoryEntry entry = new(fragment, current.Length, hashedContents);
1118     Вызывает next.AddDirectory(entry)
1119     Записывает в hashedContents значение await writer.WriteBlobAsync(next, cancellationToken)
1121     Записывает в current значение next
1124   Записывает в contents значение hashedContents
1127 Операция — await SyncAsync(layerId, contents, options, stats, cancellationToken)
```

<a id="sym-14612"></a>

## SyncAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1138 · method

```
SyncAsync(WorkspaceLayerId layerId, IBlobRef<DirectoryNode>? contents, ExtractOptions? options = null, WorkspaceSyncStats? stats = null, CancellationToken cancellationToken = default)
```

AST · строки 1138–1164

```
1140 Объявляет — LayerFlags layer = GetLayerFlag(layerId);
1142 Обновляет options операцией ??= с new ExtractOptions { Progress = new ExtractStatsLogger(_logger) }
1143 Обновляет stats операцией ??= с new WorkspaceSyncStats()
1146 Вызывает _logger.LogInformation("Creating manifest...")
1147 Объявляет — DirectoryToSync dirToSync = await CreateTreeToSyncAsync("", contents, cancellationToken);
1148 Вызывает CreateManifest(_rootDirState, dirToSync, layer)
1149 Вызывает ValidateManifest(_rootDirState, layer)
1150 Операция — await SaveAsync(cancellationToken)
1153 Вызывает RemoveOldState(_rootDirState, layer)
1154 Вызывает CreateNewState(dirToSync, layer)
1155 Операция — await SaveAsync(cancellationToken)
1158 Вызывает _logger.LogInformation("Updating workspace...")
1159 Вызывает CreateDirectories(_rootDir, dirToSync, _rootDir)
1160 Операция — await MaterializeFilesAsync(dirToSync, layer, options, stats, cancellationToken)
1161 Вызывает RemoveIntermediates(_rootDirState)
1162 Вызывает UpdateMetadata(dirToSync, _rootDirState, layer)
1163 Операция — await SaveAsync(cancellationToken)
```

<a id="sym-14613"></a>

## CreateTreeToSyncAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1168 · method

```
CreateTreeToSyncAsync(string name, IBlobRef<DirectoryNode>? dirNodeRef, CancellationToken cancellationToken)
```

AST · строки 1168–1201

```
1170 Объявляет — DirectoryToSync dirToSync = new(name);
1172 Если dirNodeRef != null
1174   Объявляет — DirectoryNode dirNode = await dirNodeRef.ReadBlobAsync(cancellationToken);
1176   Перебор — foreach (DirectoryEntry subDirEntry in dirNode.Directories)
1178     Объявляет — DirectoryToSync subDirToSync = await CreateTreeToSyncAsync(subDirEntry.Name, subDirEntry.Handle, cancellationToken);
1179     Вызывает dirToSync.Directories.Add(subDirEntry.Name, subDirToSync)
1182   Перебор — foreach (FileEntry fileEntry in dirNode.Files)
1184     Объявляет — FileToSync fileToSync = new(fileEntry);
1186     Объявляет — HashInfo? copyFrom;
1187     Если _hashes.TryGetValue(fileEntry.Hash, out copyFrom)
1189       Записывает в fileToSync.CopyFrom значение copyFrom
1192     Иначе
1193       Записывает в fileToSync.Chunks значение await fileEntry.Target.EnumerateLeafNodesAsync(cancellationToken).ToListAsync(cancellationToken)
1196     Вызывает dirToSync.Files.Add(fileEntry.Name, fileToSync)
1200 Возвращает dirToSync
```

<a id="sym-14614"></a>

## CreateManifest

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1206 · method

```
CreateManifest(DirectoryState dirState, DirectoryToSync dirToSync, LayerFlags layer)
```

AST · строки 1206–1219

```
1209 Вызывает dirState.ClearPendingActions()
1212 Вызывает ScheduleRemoveActions(dirState, dirToSync, layer)
1215 Вызывает ScheduleMoveActions(dirToSync, layer)
1218 Вызывает ScheduleCopyActions(dirToSync)
```

<a id="sym-14615"></a>

## ScheduleRemoveActions

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1222 · method

```
ScheduleRemoveActions(DirectoryState dirState, DirectoryToSync dirToSync, LayerFlags layer)
```

AST · строки 1222–1307

```
1224 Записывает в dirToSync.State значение dirState
1225 Обновляет dirToSync.State.Layers операцией |= с layer
1227 Перебор — foreach (DirectoryState subDirState in dirState.Directories)
1229   Объявляет — DirectoryToSync? subDirToSync;
1230   Если dirToSync.Directories.TryGetValue(subDirState.Name, out subDirToSync)
1232     Если !String.Equals(subDirState.Name, subDirToSync.Name, StringComparison.Ordinal)
1235       Вызывает subDirState.SetPendingAction(PendingFlags.RemoveFromLayer | PendingFlags.RemoveFromDisk | PendingFlags.ForceRenameOrRemove)
1238     Иначе
1240       Вызывает ScheduleRemoveActions(subDirState, subDirToSync, layer)
1243   Иначе
1243     Если dirToSync.Files.ContainsKey(subDirState.Name)
1246       Вызывает subDirState.SetPendingAction(PendingFlags.RemoveFromLayer | PendingFlags.RemoveFromDisk | PendingFlags.ForceRenameOrRemove)
1249     Иначе
1250       Если subDirState.Layers == layer
1253         Вызывает subDirState.SetPendingAction(PendingFlags.RemoveFromLayer | PendingFlags.RemoveFromDisk)
1255       Иначе
1255         Если (subDirState.Layers & layer) != 0
1258           Вызывает subDirState.SetPendingAction(PendingFlags.RemoveFromLayer)
1263 Перебор — foreach (FileState fileState in dirState.Files)
1265   Объявляет — FileToSync? fileToSync;
1266   Если dirToSync.Files.TryGetValue(fileState.Name, out fileToSync)
1268     Если !String.Equals(fileState.Name, fileToSync.Name, StringComparison.Ordinal)
1271       Вызывает fileState.SetPendingAction(PendingFlags.RemoveFromLayer | PendingFlags.RemoveFromDisk | PendingFlags.ForceRenameOrRemove)
1273     Иначе
1273       Если fileState.Hash == fileToSync.Entry.Hash
1276         Обновляет fileState.Layers операцией &= с ~LayerFlags.Pending
1277         Обновляет fileState.Layers операцией |= с layer
1278         Записывает в fileState.Pending значение PendingFlags.None
1280         Записывает в fileToSync.State значение fileToSync.MoveFrom = fileState
1283       Иначе
1285         Вызывает fileState.SetPendingAction(PendingFlags.RemoveFromLayer | PendingFlags.RemoveFromDisk)
1288   Иначе
1288     Если (dirToSync.Directories.ContainsKey(fileState.Name))
1291       Вызывает fileState.SetPendingAction(PendingFlags.RemoveFromLayer | PendingFlags.RemoveFromDisk | PendingFlags.ForceRenameOrRemove)
1294     Иначе
1295       Если fileState.Layers == layer
1298         Вызывает fileState.SetPendingAction(PendingFlags.RemoveFromLayer | PendingFlags.RemoveFromDisk)
1300       Иначе
1300         Если (fileState.Layers & layer) != 0
1303           Вызывает fileState.SetPendingAction(PendingFlags.RemoveFromLayer)
```

<a id="sym-14616"></a>

## ScheduleMoveActions

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1310 · method

```
ScheduleMoveActions(DirectoryToSync dirToSync, LayerFlags layer)
```

AST · строки 1310–1336

```
1312 Перебор — foreach (DirectoryToSync subDirToSync in dirToSync.Directories.Values)
1314   Вызывает ScheduleMoveActions(subDirToSync, layer)
1317 Перебор — foreach (FileToSync fileToSync in dirToSync.Files.Values)
1319   Если fileToSync.CopyFrom != null && fileToSync.MoveFrom == null
1321     Объявляет — FileState? sourceFile = FindFileToMove(fileToSync.CopyFrom, layer);
1322     Если sourceFile != null
1324       Если (sourceFile.Pending & PendingFlags.RemoveFromDisk) != 0
1326         Обновляет sourceFile.Pending операцией ^= с PendingFlags.RemoveFromDisk | PendingFlags.Move
1328       Иначе
1328         Если sourceFile.Layers == LayerFlags.Cache
1330           Вызывает sourceFile.SetPendingAction(PendingFlags.Move)
1332       Записывает в fileToSync.MoveFrom значение sourceFile
```

<a id="sym-14617"></a>

## FindFileToMove

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1338 · method

```
FindFileToMove(HashInfo hashInfo, LayerFlags layer)
```

AST · строки 1338–1353

```
1340 Объявляет — FileState? cacheFile = null;
1341 Перебор — foreach (FileState fileState in hashInfo.Files)
1343   Если fileState.Layers == (layer | LayerFlags.Pending) && (fileState.Pending & PendingFlags.RemoveFromDisk) != 0
1345     Возвращает fileState
1347   Иначе
1347     Если (fileState.Layers & LayerFlags.Cache) != 0
1349       Записывает в cacheFile значение fileState
1352 Возвращает cacheFile
```

<a id="sym-14618"></a>

## ScheduleCopyActions

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1356 · method

```
ScheduleCopyActions(DirectoryToSync dirToSync)
```

AST · строки 1356–1374

```
1358 Перебор — foreach (DirectoryToSync subDirToSync in dirToSync.Directories.Values)
1360   Вызывает ScheduleCopyActions(subDirToSync)
1363 Перебор — foreach (FileToSync fileToSync in dirToSync.Files.Values)
1365   Если fileToSync.CopyFrom != null
1367     Объявляет — FileState? sourceFile = FindFileForCopy(fileToSync.CopyFrom);
1368     Если sourceFile != null && (sourceFile.Pending & PendingFlags.RemoveFromDisk) != 0
1370       Обновляет sourceFile.Pending операцией ^= с PendingFlags.RemoveFromDisk | PendingFlags.Copy
```

<a id="sym-14619"></a>

## FindFileForCopy

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1383 · method

```
FindFileForCopy(HashInfo hashInfo, PendingFlags pendingMask, PendingFlags pendingFlag)
```

AST · строки 1383–1401

```
1385 Перебор — foreach (FileState fileState in hashInfo.Files)
1387   Если (fileState.Pending & pendingMask) == pendingFlag
1389     Возвращает fileState
1392 Перебор — foreach (ChunkInfo chunkInfo in hashInfo.Chunks)
1394   Объявляет — FileState? fileState = FindFileForCopy(chunkInfo.WithinHashInfo, pendingMask, pendingFlag);
1395   Если fileState != null
1397     Возвращает fileState
1400 Возвращает null
```

<a id="sym-14620"></a>

## ValidateManifest

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1403 · method

```
ValidateManifest(DirectoryState dirState, LayerFlags layer)
```

AST · строки 1403–1429

```
1405 Перебор — foreach (DirectoryState subDirState in dirState.Directories)
1407   Если (subDirState.Layers & LayerFlags.Pending) != 0
1409     Объявляет — LayerFlags otherLayers = subDirState.Layers & ~(layer | LayerFlags.Pending);
1410     Если (subDirState.Pending & (PendingFlags.Move | PendingFlags.RemoveFromDisk)) != 0 && otherLayers != 0
1412       Выбрасывает исключение — throw new WorkspaceException($"Cannot remove {subDirState.GetPath()}: directory is referenced by other layers ({GetLayerNames(otherLayers)})");
1415     Иначе
1416       Вызывает ValidateManifest(subDirState, layer)
1421 Перебор — foreach (FileState fileState in dirState.Files)
1423   Объявляет — LayerFlags otherLayers = fileState.Layers & ~(layer | LayerFlags.Pending);
1424   Если (fileState.Pending & (PendingFlags.Move | PendingFlags.RemoveFromDisk)) != 0 && otherLayers != 0
1426     Выбрасывает исключение — throw new WorkspaceException($"Cannot remove {fileState.GetPath()}: file is referenced by other layers ({GetLayerNames(otherLayers)})");
```

<a id="sym-14621"></a>

## CreateNewState

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1433 · method

```
CreateNewState(DirectoryToSync dirToSync, LayerFlags layer)
```

AST · строки 1433–1441

```
1435 Объявляет — DirectoryState dirState = dirToSync.State ?? throw new InvalidDataException();
1436 Перебор — foreach ((string name, DirectoryToSync subDirToSync) in dirToSync.Directories)
1438   Обновляет subDirToSync.State операцией ??= с dirState.AddDirectory(name, layer)
1439   Вызывает CreateNewState(subDirToSync, layer)
```

<a id="sym-14622"></a>

## CreateDirectories

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1443 · method

```
CreateDirectories(DirectoryReference dirRef, DirectoryToSync dirToSync, DirectoryReference rootDir)
```

AST · строки 1443–1458

```
1446 Перебор — foreach ((string name, DirectoryToSync subDirToSync) in dirToSync.Directories)
1448   Объявляет — DirectoryReference subDirRef = DirectoryReference.Combine(dirRef, name);
1450   Если !subDirRef.IsUnderDirectory(rootDir)
1452     Выбрасывает исключение — throw new InvalidDataException($"Directory node entry '{name}' would write outside the workspace root");
1454   Вызывает DirectoryReference.CreateDirectory(subDirRef)
1456   Вызывает CreateDirectories(subDirRef, subDirToSync, rootDir)
```

<a id="sym-14623"></a>

## RemoveIntermediates

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1460 · method

```
RemoveIntermediates(DirectoryState dirState)
```

AST · строки 1460–1475

```
1462 Перебор — foreach (DirectoryState subDirState in dirState.Directories)
1464   Вызывает RemoveIntermediates(subDirState)
1467 Перебор — foreach (FileState fileState in dirState.Files)
1469   Если (fileState.Layers & LayerFlags.Cache) != 0 || (fileState.Pending & PendingFlags.Copy) != 0
1471     Объявляет — FileInfo fileInfo = GetFileInfo(fileState);
1472     Вызывает FileUtils.ForceDeleteFile(fileInfo)
```

<a id="sym-14624"></a>

## UpdateMetadata

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1477 · method

```
UpdateMetadata(DirectoryToSync dirToSync, DirectoryState dirState, LayerFlags layer)
```

AST · строки 1477–1516

```
1479 Перебор — foreach ((string subDirName, DirectoryToSync subDirToSync) in dirToSync.Directories)
1481   Объявляет — DirectoryState subDirState = dirState.FindOrAddDirectory(subDirName, layer);
1482   Вызывает UpdateMetadata(subDirToSync, subDirState, layer)
1485 Перебор — foreach (FileToSync fileToSync in dirToSync.Files.Values)
1487   Объявляет — OutputFile outputFile = fileToSync.OutputFile!;
1489   Объявляет — FileState? fileState = fileToSync.State;
1490   Если fileState == null
1492     Записывает в fileState значение dirState.AddFile(outputFile.FileEntry.Name, fileToSync.Entry.Hash, layer)
1493     Вызывает fileState.Update(outputFile.FileInfo)
1495     Объявляет — HashInfo hashInfo = AddFileToHashLookup(fileState);
1497     Если fileToSync.Chunks != null
1499       Объявляет — long offset = 0;
1500       Перебор — foreach (LeafChunkedDataNodeRef chunkRef in fileToSync.Chunks!)
1502         Объявляет — ChunkInfo chunkInfo = new(hashInfo, offset, chunkRef.Length);
1504         Объявляет — HashInfo chunkHashInfo = FindOrAddHashInfo(chunkRef.Hash, chunkRef.Length);
1505         Вызывает chunkHashInfo.AddChunk(chunkInfo)
1507         Обновляет offset операцией += с chunkRef.Length
1512   Иначе
1513     Вызывает fileState.Update(outputFile.FileInfo)
```

<a id="sym-14625"></a>

## RemoveOldState

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1518 · method

```
RemoveOldState(DirectoryState dirState, LayerFlags layer)
```

AST · строки 1518–1568

```
1520 Объявляет — List<DirectoryState> removeDirs = [];
1521 Перебор — foreach (DirectoryState subDirState in dirState.Directories)
1523   Вызывает RemoveOldState(subDirState, layer)
1525   Если (subDirState.Pending & PendingFlags.RemoveFromLayer) != 0
1527     Обновляет subDirState.Layers операцией &= с ~layer
1529   Если (subDirState.Pending & PendingFlags.RemoveFromDisk) != 0
1531     Вызывает removeDirs.Add(subDirState)
1535 Объявляет — List<FileState> cacheFiles = [];
1536 Объявляет — List<FileState> removeFiles = [];
1537 Перебор — foreach (FileState fileState in dirState.Files)
1539   Если (fileState.Pending & PendingFlags.RemoveFromLayer) != 0
1541     Обновляет fileState.Layers операцией &= с ~layer
1544   Если (fileState.Pending & PendingFlags.ForceRenameOrRemove) != 0
1546     Вызывает cacheFiles.Add(fileState)
1548   Иначе
1548     Если (fileState.Pending & PendingFlags.RemoveFromDisk) != 0
1550       Вызывает removeFiles.Add(fileState)
1554 Перебор — foreach (FileState cacheFile in cacheFiles)
1556   Вызывает MoveFileToCache(cacheFile)
1559 Перебор — foreach (FileState removeFile in removeFiles)
1561   Вызывает DeleteFile(removeFile)
1564 Перебор — foreach (DirectoryState removeDir in removeDirs)
1566   Вызывает DeleteDirectory(removeDir)
```

<a id="sym-14626"></a>

## MaterializeFilesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1570 · method

```
MaterializeFilesAsync(DirectoryToSync dirToSync, LayerFlags layer, ExtractOptions options, WorkspaceSyncStats stats, CancellationToken cancellationToken)
```

AST · строки 1570–1602

```
1573 Объявляет — Channel<ChunkCopyRequest> chunkCopyRequests = Channel.CreateUnbounded<ChunkCopyRequest>();
1574 Объявляет — Channel<ChunkReadRequest> chunkReadRequests = Channel.CreateUnbounded<ChunkReadRequest>();
1575 Операция — await FindChunkActionsAsync("", dirToSync, _rootDirState, layer, chunkCopyRequests.Writer, chunkReadRequests.Writer, stats, cancellationToken)
1576 Вызывает chunkCopyRequests.Writer.Complete()
1577 Вызывает chunkReadRequests.Writer.Complete()
1580 Объявляет — int numReadTasks = options.NumReadTasks ?? ExtractOptions.DefaultNumReadTasks;
1581 Объявляет — int numDecodeTasks = options.NumDecodeTasks ?? ExtractOptions.DefaultNumDecodeTasks;
1582 Объявляет — int numWriteTasks = 16;
1584 Объявляет — using BatchOutputWriter outputWriter = new(_logger);
1585 Объявляет — using BatchChunkReader batchReader = new(outputWriter.RequestWriter) { VerifyHashes = options.VerifyOutput };
1587 Область использования — await using (AsyncPipeline pipeline = new(cancellationToken))
1589   Объявляет — Task[] copyTasks = pipeline.AddTasks(8, ct => CopyChunksAsync(chunkCopyRequests.Reader, outputWriter.RequestWriter, ct));
1590   Объявляет — Task[] readTasks = batchReader.AddToPipeline(pipeline, numReadTasks, numDecodeTasks, chunkReadRequests.Reader);
1591   Записывает в _ значение Task.WhenAll(Enumerable.Concat(copyTasks, readTasks)).ContinueWith(_ => outputWriter.RequestWriter.TryComplete(), TaskScheduler.Default)
1593   Объявляет — Task[] writeTasks = outputWriter.AddToPipeline(pipeline, numWriteTasks);
1595   Если options.Progress != null
1597     Записывает в _ значение pipeline.AddTask(ctx => DirectoryNodeExtract.UpdateStatsAsync(batchReader, outputWriter, Task.WhenAll(writeTasks), options.Progress, options.ProgressUpdateFrequency, ctx))
1600   Операция — await pipeline.WaitForCompletionAsync()
```

<a id="sym-14627"></a>

## FindChunkActionsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1604 · method

```
FindChunkActionsAsync(string path, DirectoryToSync dirToSync, DirectoryState dirState, LayerFlags layer, ChannelWriter<ChunkCopyRequest> copyRequests, ChannelWriter<ChunkReadRequest> readRequests, WorkspaceSyncStats stats, CancellationToken cancellationToken)
```

AST · строки 1604–1688

```
1606 Перебор — foreach ((string subDirName, DirectoryToSync subDirToSync) in dirToSync.Directories)
1609   Если !DirectoryReference.Combine(_rootDir, $"{path}{subDirName}").IsUnderDirectory(_rootDir)
1611     Выбрасывает исключение — throw new InvalidDataException($"Directory node entry '{path}{subDirName}' would write outside the workspace root");
1613   Объявляет — DirectoryState subDirState = dirState.FindOrAddDirectory(subDirName, layer);
1614   Операция — await FindChunkActionsAsync($"{path}{subDirName}/", subDirToSync, subDirState, layer, copyRequests, readRequests, stats, cancellationToken)
1617 Перебор — foreach ((string fileName, FileToSync fileToSync) in dirToSync.Files)
1619   Если !fileToSync.Complete
1622     Объявляет — FileReference fileRef = FileReference.Combine(_rootDir, $"{path}{fileName}");
1623     Если !fileRef.IsUnderDirectory(_rootDir)
1625       Выбрасывает исключение — throw new InvalidDataException($"Directory node entry '{path}{fileName}' would write outside the workspace root");
1627     Объявляет — FileInfo fileInfo = fileRef.ToFileInfo();
1628     Объявляет — OutputFile outputFile = new(path, fileInfo, fileToSync.Entry);
1629     Записывает в fileToSync.OutputFile значение outputFile
1631     Если fileToSync.Chunks == null
1633       Если fileToSync.MoveFrom != null
1635         Если fileToSync.MoveFrom == fileToSync.State
1637           Операция — stats.NumFilesKept++
1640         Иначе
1641           Вызывает MoveFile(fileToSync.MoveFrom, dirState, fileToSync.Entry.Name, layer)
1642           Записывает в fileToSync.State значение fileToSync.MoveFrom
1644           Операция — stats.NumFilesMoved++
1647       Иначе
1647         Если fileToSync.CopyFrom != null
1649           Объявляет — FileState sourceFile = fileToSync.CopyFrom!.Files[0];
1650           Объявляет — SourceChunk sourceChunk = new(sourceFile, 0, sourceFile.Length, sourceFile.Hash);
1652           Вызывает outputFile.IncrementRemaining()
1654           Объявляет — ChunkCopyRequest copyRequest = new(outputFile, 0, sourceChunk);
1655           Операция — await copyRequests.WriteAsync(copyRequest, cancellationToken)
1657           Обновляет stats.NumBytesReused операцией += с sourceFile.Length
1661     Иначе
1662       Объявляет — long offset = 0;
1663       Перебор — foreach (LeafChunkedDataNodeRef leafNodeRef in fileToSync.Chunks)
1665         Вызывает outputFile.IncrementRemaining()
1667         Объявляет — SourceChunk? sourceChunk = TryGetSourceChunk(leafNodeRef.Hash);
1668         Если sourceChunk != null
1670           Объявляет — ChunkCopyRequest copyRequest = new(outputFile, offset, sourceChunk);
1671           Операция — await copyRequests.WriteAsync(copyRequest, cancellationToken)
1673           Обновляет stats.NumBytesReused операцией += с leafNodeRef.Length
1676         Иначе
1677           Объявляет — ChunkReadRequest readRequest = new(outputFile, offset, leafNodeRef);
1678           Операция — await readRequests.WriteAsync(readRequest, cancellationToken)
1680           Обновляет stats.NumBytesDownloaded операцией += с leafNodeRef.Length
1683         Обновляет offset операцией += с leafNodeRef.Length
```

<a id="sym-14628"></a>

## ChunkCopyRequest

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1690 · method

```
ChunkCopyRequest(OutputFile OutputFile, long Offset, SourceChunk SourceChunk)
```

Явное объявление · строки 1690–1690

```
1690 Первичный конструктор типа ChunkCopyRequest. При создании экземпляра передаются параметры (OutputFile OutputFile, long Offset, SourceChunk SourceChunk). Вид объявления — record_declaration.
```

<a id="sym-14629"></a>

## CopyChunksAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1692 · method

```
CopyChunksAsync(ChannelReader<ChunkCopyRequest> copyRequests, ChannelWriter<OutputChunk[]> outputRequests, CancellationToken cancellationToken)
```

AST · строки 1692–1745

```
1694 Перебор — await foreach (ChunkCopyRequest copyRequest in copyRequests.ReadAllAsync(cancellationToken))
1696   Объявляет — FileStreamOptions options = new() { Mode = FileMode.Open, Share = FileShare.Read, Access = FileAccess.Read, Options = FileOptions.Asynchronous, BufferSize = 0, };
1705   Объявляет — SourceChunk sourceChunk = copyRequest.SourceChunk;
1706   Объявляет — FileInfo sourceFile = GetFileInfo(sourceChunk.File);
1708   Объявляет — using Blake3.Hasher hasher = Blake3.Hasher.New();
1709   Область использования — using (FileStream sourceStream = sourceFile.Open(options))
1711     Вызывает sourceStream.Seek(sourceChunk.Offset, SeekOrigin.Begin)
1713     Объявляет — long remaining = sourceChunk.Length;
1715     Операция — #pragma warning disable CA2000
1716     Объявляет — OutputChunk? outputChunk = null;
1717     Цикл с условием — while (outputChunk == null || remaining > 0)
1719       Объявляет — int length = (int)Math.Min(remaining, 256 * 1024);
1721       Объявляет — byte[] data = new byte[length];
1722       Операция — await sourceStream.ReadExactlyAsync(data, cancellationToken)
1724       Вызывает hasher.Update(data)
1726       Если outputChunk != null
1728         Вызывает copyRequest.OutputFile.IncrementRemaining()
1729         Операция — await outputRequests.WriteAsync([outputChunk], cancellationToken)
1732       Записывает в outputChunk значение new OutputChunk(copyRequest.OutputFile, copyRequest.Offset, data, sourceChunk, null)
1733       Обновляет remaining операцией -= с length
1735     Операция — await outputRequests.WriteAsync([outputChunk], cancellationToken)
1736     Операция — #pragma warning restore CA2000
1739   Объявляет — IoHash hash = IoHash.FromBlake3(hasher);
1740   Если hash != sourceChunk.Hash
1742     Выбрасывает исключение — throw new WorkspaceException($"Source data does not have correct hash; expected {sourceChunk.Hash}, actually {hash} ({sourceFile}, offset: {sourceChunk.Offset}, length: {sourceChunk.Length})");
```

<a id="sym-14630"></a>

## SourceChunk

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1747 · method

```
SourceChunk(FileState File, long Offset, long Length, IoHash Hash)
```

Границы Ctags · строки 1747–1752

```
1750 Вложенное определение — public override string ToString()
```

<a id="sym-14631"></a>

## TryGetSourceChunk

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1754 · method

```
TryGetSourceChunk(IoHash hash)
```

AST · строки 1754–1765

```
1756 Объявляет — HashInfo? hashInfo;
1757 Если _hashes.TryGetValue(hash, out hashInfo)
1759   Возвращает TryGetSourceChunk(hashInfo)
1762 Иначе
1763   Возвращает null
```

<a id="sym-14632"></a>

## TryGetSourceChunk

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1767 · method

```
TryGetSourceChunk(HashInfo hashInfo)
```

AST · строки 1767–1784

```
1769 Если hashInfo.Files.Count > 0
1771   Возвращает new SourceChunk(hashInfo.Files[0], 0, hashInfo.Length, hashInfo.Hash)
1774 Перебор — foreach (ChunkInfo chunkInfo in hashInfo.Chunks)
1776   Объявляет — SourceChunk? otherChunk = TryGetSourceChunk(chunkInfo.WithinHashInfo);
1777   Если otherChunk != null
1779     Возвращает new SourceChunk(otherChunk.File, otherChunk.Offset + chunkInfo.Offset, hashInfo.Length, hashInfo.Hash)
1783 Возвращает null
```

<a id="sym-14633"></a>

## TryCopyCachedDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1786 · method

```
TryCopyCachedDataAsync(HashInfo hashInfo, long offset, long length, Stream outputStream, CancellationToken cancellationToken)
```

AST · строки 1786–1803

```
1788 Перебор — foreach (FileState file in hashInfo.Files)
1790   Если await TryCopyChunkAsync(file, offset, length, outputStream, cancellationToken)
1792     Возвращает true
1795 Перебор — foreach (ChunkInfo chunk in hashInfo.Chunks)
1797   Если await TryCopyCachedDataAsync(chunk.WithinHashInfo, chunk.Offset, chunk.Length, outputStream, cancellationToken)
1799     Возвращает true
1802 Возвращает false
```

<a id="sym-14634"></a>

## TryCopyChunkAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1805 · method

```
TryCopyChunkAsync(FileState file, long offset, long length, Stream outputStream, CancellationToken cancellationToken)
```

AST · строки 1805–1831

```
1807 Объявляет — FileInfo fileInfo = GetFileInfo(file);
1808 Если fileInfo.Exists
1810   Объявляет — long initialPosition = outputStream.Position;
1812   Объявляет — using FileStream inputStream = fileInfo.OpenRead();
1813   Вызывает inputStream.Seek(offset, SeekOrigin.Begin)
1815   Объявляет — byte[] tempBuffer = new byte[65536];
1816   Цикл с условием — while (length > 0)
1818     Объявляет — int readSize = await inputStream.ReadAsync(tempBuffer.AsMemory(0, (int)Math.Min(length, tempBuffer.Length)), cancellationToken);
1819     Если readSize == 0
1821       Вызывает outputStream.Seek(initialPosition, SeekOrigin.Begin)
1822       Вызывает outputStream.SetLength(initialPosition)
1823       Возвращает false
1826     Операция — await outputStream.WriteAsync(tempBuffer.AsMemory(0, readSize), cancellationToken)
1827     Обновляет length операцией -= с readSize
1830 Возвращает true
```

<a id="sym-14635"></a>

## DirectoryAdded

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1837 · method

```
DirectoryAdded(string path, DirectoryState parentDir, DirectoryInfo subDirInfo)
```

AST · строки 1837–1838

```
1838 Пустое тело функции.
```

<a id="sym-14636"></a>

## DirectoryRemoved

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1840 · method

```
DirectoryRemoved(string path, DirectoryState dirState)
```

AST · строки 1840–1841

```
1841 Пустое тело функции.
```

<a id="sym-14637"></a>

## FileAdded

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1843 · method

```
FileAdded(string path, DirectoryState parentDir, FileInfo fileInfo)
```

AST · строки 1843–1844

```
1844 Пустое тело функции.
```

<a id="sym-14638"></a>

## FileModified

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1846 · method

```
FileModified(string path, FileState fileState, FileInfo fileInfo)
```

AST · строки 1846–1847

```
1847 Пустое тело функции.
```

<a id="sym-14639"></a>

## FileUnmodified

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1849 · method

```
FileUnmodified(string path, FileState fileState, FileInfo fileInfo)
```

AST · строки 1849–1850

```
1850 Пустое тело функции.
```

<a id="sym-14640"></a>

## FileRemoved

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1852 · method

```
FileRemoved(string path, FileState fileState)
```

AST · строки 1852–1853

```
1853 Пустое тело функции.
```

<a id="sym-14641"></a>

## ScanWorkspaceAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 1856 · method

```
ScanWorkspaceAsync(Visitor visitor, FileFilter filter, WorkspaceStatusFlags flags, ChannelWithRefCount<DirectoryState> channel, CancellationToken cancellationToken)
```

AST · строки 1856–1979

```
1858 Перебор — await foreach (DirectoryState dirState in channel.Reader.ReadAllAsync(cancellationToken))
1860   Объявляет — DirectoryInfo dirInfo = GetDirectoryReference(dirState).ToDirectoryInfo();
1863   Объявляет — Dictionary<string, FileInfo> nameToFileInfo = new(StringComparer.Ordinal);
1864   Объявляет — Dictionary<string, DirectoryInfo> nameToDirectoryInfo = new(StringComparer.Ordinal);
1865   Перебор — foreach (FileSystemInfo fileSystemInfo in dirInfo.EnumerateFileSystemInfos())
1867     Если fileSystemInfo is FileInfo fileInfo
1869       Вызывает nameToFileInfo.Add(fileInfo.Name, fileInfo)
1871     Иначе
1871       Если fileSystemInfo is DirectoryInfo directoryInfo && !IsRelativeDir(fileSystemInfo.Name)
1873         Вызывает nameToDirectoryInfo.Add(directoryInfo.Name, directoryInfo)
1878   Перебор — foreach (DirectoryInfo subDirInfo in nameToDirectoryInfo.Values)
1880     Если !dirState.TryGetDirectoryCaseSensitive(subDirInfo.Name, out _)
1882       Если (flags & WorkspaceStatusFlags.DirectoryAdded) != 0
1884         Объявляет — string path = dirState.GetChildPath(subDirInfo.Name);
1885         Если filter.Matches(path)
1887           Вызывает visitor.DirectoryAdded(path, dirState, subDirInfo)
1894   Если dirState != _hordeDirState
1897     Перебор — foreach (FileInfo fileInfo in nameToFileInfo.Values)
1899       Если !dirState.TryGetFileCaseSensitive(fileInfo.Name, out _)
1901         Если (flags & WorkspaceStatusFlags.FileAdded) != 0
1903           Объявляет — string path = dirState.GetChildPath(fileInfo.Name);
1904           Если filter.Matches(path)
1906             Вызывает visitor.FileAdded(path, dirState, fileInfo)
1913     Перебор — foreach (FileState fileState in dirState.Files)
1915       Если !nameToFileInfo.TryGetValue(fileState.Name, out FileInfo? fileInfo)
1917         Если (flags & WorkspaceStatusFlags.FileRemoved) != 0
1919           Объявляет — string path = fileState.GetPath();
1920           Если filter.Matches(path)
1922             Вызывает visitor.FileRemoved(path, fileState)
1926       Иначе
1926         Если fileState.IsModified(fileInfo)
1928           Если (flags & WorkspaceStatusFlags.FileModified) != 0
1930             Объявляет — string path = fileState.GetPath();
1931             Если filter.Matches(path)
1933               Вызывает visitor.FileModified(path, fileState, fileInfo)
1938         Иначе
1939           Если (flags & WorkspaceStatusFlags.FileUnmodified) != 0
1941             Объявляет — string path = fileState.GetPath();
1942             Если filter.Matches(path)
1944               Вызывает visitor.FileUnmodified(path, fileState, fileInfo)
1952   Перебор — foreach (DirectoryState subDirState in dirState.Directories)
1954     Если nameToDirectoryInfo.ContainsKey(subDirState.Name)
1956       Объявляет — string path = subDirState.GetPath();
1957       Если filter.PossiblyMatches(path)
1959         Вызывает channel.AddRef()
1960         Операция — await channel.Writer.WriteAsync(subDirState, cancellationToken)
1964     Иначе
1965       Если (flags & WorkspaceStatusFlags.DirectoryRemoved) != 0
1967         Объявляет — string path = subDirState.GetPath();
1968         Если filter.Matches(path)
1970           Вызывает visitor.DirectoryRemoved(path, subDirState)
1977   Вызывает channel.Release()
```

<a id="sym-14642"></a>

## DirectoryAdded

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2011 · method

```
DirectoryAdded(string path, DirectoryState parentDir, DirectoryInfo subDirInfo)
```

AST · строки 2011–2012

```
2012 Результат выражения — WriteLine($"{FormatPath(path)}/ (added)", ConsoleColor.Green)
```

<a id="sym-14643"></a>

## DirectoryRemoved

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2014 · method

```
DirectoryRemoved(string path, DirectoryState dirState)
```

AST · строки 2014–2015

```
2015 Результат выражения — WriteLine($"{FormatPath(path)}/ (removed)", ConsoleColor.Red)
```

<a id="sym-14644"></a>

## FileAdded

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2017 · method

```
FileAdded(string path, DirectoryState parentDir, FileInfo fileInfo)
```

AST · строки 2017–2018

```
2018 Результат выражения — WriteLine($"{FormatPath(path)} (added)", ConsoleColor.Green)
```

<a id="sym-14645"></a>

## FileModified

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2020 · method

```
FileModified(string path, FileState fileState, FileInfo fileInfo)
```

AST · строки 2020–2021

```
2021 Результат выражения — WriteLine($"{FormatPath(path)} (modified)", ConsoleColor.Yellow)
```

<a id="sym-14646"></a>

## FileUnmodified

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2023 · method

```
FileUnmodified(string path, FileState fileState, FileInfo fileInfo)
```

AST · строки 2023–2024

```
2024 Результат выражения — WriteLine(FormatPath(path), null)
```

<a id="sym-14647"></a>

## FileRemoved

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2026 · method

```
FileRemoved(string path, FileState fileState)
```

AST · строки 2026–2027

```
2027 Результат выражения — WriteLine($"{FormatPath(path)} (removed)", ConsoleColor.Red)
```

<a id="sym-14648"></a>

## FormatPath

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2029 · method

```
FormatPath(string path)
```

AST · строки 2029–2030

```
2030 Результат выражения — path.Replace(Path.DirectorySeparatorChar, '/')
```

<a id="sym-14649"></a>

## WriteLine

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2032 · method

```
WriteLine(string text, ConsoleColor? color)
```

AST · строки 2032–2049

```
2034 Под блокировкой — lock (_lockObject)
2036   Записывает в AnyChanges значение true
2038   Если color == null
2040     Вызывает Console.WriteLine(text)
2043   Иначе
2044     Записывает в Console.ForegroundColor значение color.Value
2045     Вызывает Console.WriteLine(text)
2046     Вызывает Console.ResetColor()
```

<a id="sym-14650"></a>

## ReconcileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2060 · method

```
ReconcileAsync(CancellationToken cancellationToken = default)
```

AST · строки 2060–2061

```
2061 Результат выражения — TrackAsync(WorkspaceLayerId.Default, null, cancellationToken)
```

<a id="sym-14651"></a>

## TrackAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2069 · method

```
TrackAsync(WorkspaceLayerId layerId, FileFilter? filter = null, CancellationToken cancellationToken = default)
```

AST · строки 2069–2093

```
2071 Объявляет — LayerFlags layer = GetLayerFlag(layerId);
2073 Обновляет filter операцией ??= с new FileFilter(FileFilterType.Include)
2075 Объявляет — byte[] buffer = new byte[2 * 1024 * 1024];
2076 Область использования — await using (AsyncPipeline pipeline = new(cancellationToken))
2078   Объявляет — using SemaphoreSlim semaphore = new(1);
2079   Объявляет — ParallelBuzHashChunker chunker = new(pipeline, buffer, LeafChunkedDataNodeOptions.Default);
2081   Объявляет — ChannelWithRefCount<DirectoryState> dirsToScan = Channel.CreateUnbounded<DirectoryState>().WithRefCount();
2082   Операция — await dirsToScan.Writer.WriteAsync(_rootDirState, cancellationToken)
2083   Обновляет dirsToScan.OnComplete операцией += с () => chunker.SourceWriter.Complete()
2085   Записывает в _ значение pipeline.AddTasks(16, token => FindFilesToReconcileAsync(filter, dirsToScan, layer, semaphore, chunker, token))
2086   Записывает в _ значение pipeline.AddTask(chunker.OutputReader, (output, token) => RegisterChunksAsync(output, layer, semaphore, token))
2088   Операция — await pipeline.WaitForCompletionAsync()
2091 Вызывает RemoveUnusedHashInfoObjects()
2092 Операция — await SaveAsync(cancellationToken)
```

<a id="sym-14652"></a>

## IsRelativeDir

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2095 · method

```
IsRelativeDir(string name)
```

AST · строки 2095–2096

```
2096 Результат выражения — (name.Length == 1 && name[0] == '.') || (name.Length == 2 && name[0] == '.' && name[1] == '.')
```

<a id="sym-14653"></a>

## FileToAdd

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2098 · method

```
FileToAdd(DirectoryState ParentDir, FileInfo FileInfo)
```

Явное объявление · строки 2098–2098

```
2098 Первичный конструктор типа FileToAdd. При создании экземпляра передаются параметры (DirectoryState ParentDir, FileInfo FileInfo). Вид объявления — record_declaration.
```

<a id="sym-14654"></a>

## FindFilesToReconcileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2100 · method

```
FindFilesToReconcileAsync(FileFilter filter, ChannelWithRefCount<DirectoryState> channel, LayerFlags layer, SemaphoreSlim semaphore, ContentChunker chunker, CancellationToken cancellationToken)
```

AST · строки 2100–2227

```
2102 Перебор — await foreach (DirectoryState dirState in channel.Reader.ReadAllAsync(cancellationToken))
2104   Если dirState == _hordeDirState
2106     Вызывает channel.Release()
2107     Переходит к следующей итерации — continue;
2110   Объявляет — DirectoryInfo dirInfo = GetDirectoryReference(dirState).ToDirectoryInfo();
2111   Объявляет — FileSystemInfo[] fileSystemInfos = dirInfo.GetFileSystemInfos();
2113   Объявляет — List<DirectoryState> addedDirectories = [];
2114   Объявляет — List<FileInfo> addedFiles = [];
2115   Область использования — using (IDisposable stateLock = await semaphore.WaitDisposableAsync(cancellationToken))
2118     Объявляет — FileState[] files = [.. dirState.Files];
2119     Объявляет — DirectoryState[] subDirStates = [.. dirState.Directories];
2122     Объявляет — Dictionary<string, FileInfo> nameToFileInfo = new(StringComparer.Ordinal);
2123     Объявляет — Dictionary<string, DirectoryInfo> nameToDirectoryInfo = new(StringComparer.Ordinal);
2124     Перебор — foreach (FileSystemInfo fileSystemInfo in fileSystemInfos)
2126       Если fileSystemInfo is FileInfo fileInfo
2128         Вызывает nameToFileInfo.Add(fileInfo.Name, fileInfo)
2130       Иначе
2130         Если fileSystemInfo is DirectoryInfo directoryInfo && !IsRelativeDir(fileSystemInfo.Name)
2132           Вызывает nameToDirectoryInfo.Add(directoryInfo.Name, directoryInfo)
2137     Перебор — foreach (DirectoryInfo subDirInfo in nameToDirectoryInfo.Values)
2139       Если !dirState.TryGetDirectoryCaseSensitive(subDirInfo.Name, out _)
2141         Объявляет — string path = dirState.GetChildPath(subDirInfo.Name);
2142         Если filter.Matches(path)
2144           Объявляет — DirectoryState subDirState = dirState.AddDirectory(subDirInfo.Name, layer);
2145           Вызывает _logger.LogInformation("Adding {Dir}", GetDirectoryReference(subDirState))
2146           Вызывает addedDirectories.Add(subDirState)
2152     Перебор — foreach (FileInfo fileInfo in nameToFileInfo.Values)
2154       Если !dirState.TryGetFileCaseSensitive(fileInfo.Name, out _)
2156         Объявляет — string path = dirState.GetChildPath(fileInfo.Name);
2157         Если filter.Matches(path)
2159           Вызывает _logger.LogInformation("Adding {File}", new FileReference(fileInfo))
2160           Вызывает addedFiles.Add(fileInfo)
2166     Перебор — foreach (FileState fileState in files)
2168       Объявляет — string path = fileState.GetPath();
2169       Если filter.Matches(path)
2171         Если !nameToFileInfo.TryGetValue(fileState.Name, out FileInfo? fileInfo)
2173           Вызывает _logger.LogInformation("Removing {File}", GetFileReference(fileState))
2174           Вызывает RemoveFileFromHashLookup(fileState)
2175           Вызывает fileState.Unlink()
2177         Иначе
2177           Если fileState.IsModified(fileInfo)
2179             Вызывает _logger.LogInformation("Updating {File}", new FileReference(fileInfo))
2181             Вызывает RemoveFileFromHashLookup(fileState)
2182             Вызывает fileState.Unlink()
2184             Вызывает addedFiles.Add(fileInfo)
2190     Перебор — foreach (DirectoryState subDirState in subDirStates)
2192       Объявляет — string path = subDirState.GetPath();
2193       Если !nameToDirectoryInfo.ContainsKey(subDirState.Name)
2195         Если filter.Matches(path)
2197           Вызывает _logger.LogInformation("Removing {File}", GetDirectoryReference(subDirState))
2199           Вызывает RemoveDirectoryFromHashLookup(subDirState)
2200           Вызывает subDirState.Unlink()
2204       Иначе
2205         Если filter.PossiblyMatches(path)
2207           Вызывает addedDirectories.Add(subDirState)
2213   Перебор — foreach (DirectoryState addedDirectory in addedDirectories)
2215     Вызывает channel.AddRef()
2216     Операция — await channel.Writer.WriteAsync(addedDirectory, cancellationToken)
2219   Перебор — foreach (FileInfo addedFile in addedFiles)
2221     Объявляет — FileChunkerSource fileSource = new(addedFile, new FileToAdd(dirState, addedFile));
2222     Операция — await chunker.SourceWriter.WriteAsync(fileSource, cancellationToken)
2225   Вызывает channel.Release()
```

<a id="sym-14655"></a>

## RegisterChunksAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2229 · method

```
RegisterChunksAsync(ChunkerOutput output, LayerFlags layer, SemaphoreSlim stateSema, CancellationToken cancellationToken)
```

AST · строки 2229–2261

```
2231 Объявляет — FileToAdd addedFile = (FileToAdd)output.UserData!;
2233 Объявляет — using Blake3.Hasher hasher = Blake3.Hasher.New();
2235 Объявляет — List<(IoHash, long)> chunks = [];
2236 Цикл с условием — while (await output.MoveNextAsync(cancellationToken))
2238   Объявляет — IoHash chunkHash = IoHash.Compute(output.Data.Span);
2239   Вызывает chunks.Add((chunkHash, output.Data.Length))
2240   Вызывает hasher.Update(output.Data.Span)
2243 Объявляет — IoHash hash = IoHash.FromBlake3(hasher);
2245 Область использования — using (IDisposable stateLock = await stateSema.WaitDisposableAsync(cancellationToken))
2247   Объявляет — FileState fileState = addedFile.ParentDir.AddFile(addedFile.FileInfo.Name, hash, layer);
2248   Вызывает fileState.Update(addedFile.FileInfo)
2250   Объявляет — HashInfo fileHashInfo = FindOrAddHashInfo(hash, addedFile.FileInfo.Length);
2251   Вызывает fileHashInfo.Files.Add(fileState)
2253   Объявляет — long offset = 0;
2254   Перебор — foreach ((IoHash chunkHash, long length) in chunks)
2256     Объявляет — HashInfo chunkHashInfo = FindOrAddHashInfo(chunkHash, length);
2257     Вызывает chunkHashInfo.AddChunk(new ChunkInfo(fileHashInfo, offset, length))
2258     Обновляет offset операцией += с length
```

<a id="sym-14656"></a>

## VerifyAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2271 · method

```
VerifyAsync(CancellationToken cancellationToken = default)
```

AST · строки 2271–2274

```
2273 Операция — await VerifyAsync(_rootDirState, cancellationToken)
```

<a id="sym-14657"></a>

## VerifyAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2276 · method

```
VerifyAsync(DirectoryState dirState, CancellationToken cancellationToken)
```

AST · строки 2276–2301

```
2278 Перебор — foreach (DirectoryState subDirState in dirState.Directories)
2280   Операция — await VerifyAsync(subDirState, cancellationToken)
2282 Перебор — foreach (FileState fileState in dirState.Files)
2284   Объявляет — FileInfo fileInfo = GetFileInfo(fileState);
2285   Если fileState.IsModified(fileInfo)
2287     Выбрасывает исключение — throw new WorkspaceException($"File {fileInfo.FullName} has been modified");
2290   Объявляет — IoHash hash;
2291   Область использования — using (FileStream stream = GetFileInfo(fileState).OpenRead())
2293     Записывает в hash значение await IoHash.ComputeAsync(stream, cancellationToken)
2296   Если hash != fileState.Hash
2298     Выбрасывает исключение — throw new WorkspaceException($"Hash for {fileInfo.FullName} was {hash}, expected {fileState.Hash}");
```

<a id="sym-14658"></a>

## AddDirToHashLookup

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2305 · method

```
AddDirToHashLookup(DirectoryState dirState)
```

AST · строки 2305–2315

```
2307 Перебор — foreach (DirectoryState subDirState in dirState.Directories)
2309   Вызывает AddDirToHashLookup(subDirState)
2311 Перебор — foreach (FileState fileState in dirState.Files)
2313   Вызывает AddFileToHashLookup(fileState)
```

<a id="sym-14659"></a>

## FindOrAddHashInfo

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2317 · method

```
FindOrAddHashInfo(IoHash hash, long length)
```

AST · строки 2317–2326

```
2319 Объявляет — HashInfo? hashInfo;
2320 Если !_hashes.TryGetValue(hash, out hashInfo)
2322   Записывает в hashInfo значение new HashInfo(hash, length)
2323   Вызывает _hashes.Add(hash, hashInfo)
2325 Возвращает hashInfo
```

<a id="sym-14660"></a>

## AddFileToHashLookup

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2328 · method

```
AddFileToHashLookup(FileState file)
```

AST · строки 2328–2333

```
2330 Объявляет — HashInfo hashInfo = FindOrAddHashInfo(file.Hash, file.Length);
2331 Вызывает hashInfo.Files.Add(file)
2332 Возвращает hashInfo
```

<a id="sym-14661"></a>

## RemoveFileFromHashLookup

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2335 · method

```
RemoveFileFromHashLookup(FileState file)
```

AST · строки 2335–2342

```
2337 Объявляет — HashInfo? hashInfo;
2338 Если _hashes.TryGetValue(file.Hash, out hashInfo)
2340   Вызывает hashInfo.Files.Remove(file)
```

<a id="sym-14662"></a>

## RemoveDirectoryFromHashLookup

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2344 · method

```
RemoveDirectoryFromHashLookup(DirectoryState dirState)
```

AST · строки 2344–2354

```
2346 Перебор — foreach (DirectoryState subDirState in dirState.Directories)
2348   Вызывает RemoveDirectoryFromHashLookup(subDirState)
2350 Перебор — foreach (FileState fileState in dirState.Files)
2352   Вызывает RemoveFileFromHashLookup(fileState)
```

<a id="sym-14663"></a>

## DeleteDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2358 · method

```
DeleteDirectory(DirectoryState dirState)
```

AST · строки 2358–2364

```
2360 Объявляет — DirectoryReference dir = GetDirectoryReference(dirState);
2361 Вызывает FileUtils.ForceDeleteDirectory(dir)
2363 Вызывает dirState.Unlink()
```

<a id="sym-14664"></a>

## GetDirectoryReference

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2366 · method

```
GetDirectoryReference(DirectoryState dirState)
```

AST · строки 2366–2371

```
2368 Объявляет — StringBuilder builder = new(_rootDir.FullName);
2369 Вызывает dirState.AppendPath(builder)
2370 Возвращает new DirectoryReference(builder.ToString(), DirectoryReference.Sanitize.None)
```

<a id="sym-14665"></a>

## MoveFileToCache

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2377 · method

```
MoveFileToCache(FileState fileState)
```

AST · строки 2377–2392

```
2379 Объявляет — DirectoryState cacheDirState = _cacheDirState;
2381 Объявляет — string name = Guid.NewGuid().ToString("N");
2382 Цикл — for (int idx = 0; idx < 2; idx++)
2384   Записывает в cacheDirState значение cacheDirState.FindOrAddDirectory(name.Substring(idx * 2, 2), LayerFlags.Cache)
2387 Объявляет — FileInfo fileInfo = GetFileInfo(fileState);
2388 Если fileInfo.Exists
2390   Вызывает MoveFile(fileState, cacheDirState, name, LayerFlags.Cache)
```

<a id="sym-14666"></a>

## MoveFile

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2394 · method

```
MoveFile(FileState fileState, DirectoryState targetDirState, string targetName, LayerFlags targetLayers)
```

AST · строки 2394–2404

```
2396 Объявляет — FileReference sourceFile = GetFileReference(fileState);
2397 Вызывает fileState.MoveTo(targetDirState, targetName, targetLayers)
2399 Объявляет — FileReference targetFile = GetFileReference(fileState);
2400 Вызывает DirectoryReference.CreateDirectory(targetFile.Directory)
2401 Вызывает FileReference.Move(sourceFile, targetFile, true)
2403 Вызывает _logger.LogDebug("Moving file from {Source} to {Target}", sourceFile, targetFile)
```

<a id="sym-14667"></a>

## DeleteFile

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2406 · method

```
DeleteFile(FileState fileState)
```

AST · строки 2406–2414

```
2408 Вызывает RemoveFileFromHashLookup(fileState)
2410 Объявляет — FileReference file = GetFileReference(fileState);
2411 Вызывает FileUtils.ForceDeleteFile(file)
2413 Вызывает fileState.Unlink()
```

<a id="sym-14668"></a>

## GetFileInfo

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2416 · method

```
GetFileInfo(FileState fileState)
```

AST · строки 2416–2419

```
2418 Возвращает GetFileReference(fileState).ToFileInfo()
```

<a id="sym-14669"></a>

## GetFileReference

Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs, строка 2421 · method

```
GetFileReference(FileState fileState)
```

AST · строки 2421–2426

```
2423 Объявляет — StringBuilder builder = new(_rootDir.FullName);
2424 Вызывает fileState.AppendPath(builder)
2425 Возвращает new FileReference(builder.ToString(), FileReference.Sanitize.None)
```

<a id="sym-14670"></a>

## WorkspaceLayerId

Source/Programs/Shared/EpicGames.Horde/Storage/WorkspaceLayerId.cs, строка 16 · method

```
WorkspaceLayerId(StringId Id)
```

AST · строки 16–50

```
27 Инициализирует — : this(new StringId(id))
28 Пустое тело функции.
```

<a id="sym-14671"></a>

## InvalidStreamException

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 25 · method

```
InvalidStreamException()
```

Границы Ctags · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-14672"></a>

## InvalidStreamException

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 30 · method

```
InvalidStreamException(string message)
```

Границы Ctags · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-14673"></a>

## InvalidStreamException

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 35 · method

```
InvalidStreamException(string message, Exception innerEx)
```

Границы Ctags · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-14674"></a>

## RefreshAsync

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 146 · method

```
RefreshAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Get the latest stream state
</summary>
<param name="cancellationToken">Cancellation toke for this operation</param>
<returns>Updated stream, or null if it no longer exists</returns>
```

<a id="sym-14675"></a>

## TryUpdateScheduleTriggerAsync

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 166 · method

```
TryUpdateScheduleTriggerAsync(TemplateId templateRefId, DateTime? lastTriggerTimeUtc, CommitIdWithOrder? lastTriggerCommitId, List<JobId> newActiveJobs, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Attempts to update the last trigger time for a schedule
</summary>
<param name="templateRefId">The template ref id</param>
<param name="lastTriggerTimeUtc">New last trigger time for the schedule</param>
<param name="lastTriggerCommitId">New last trigger commit for the schedule</param>
<param name="newActiveJobs">New list of active jobs</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>The updated stream if successful, null otherwise</returns>
```

<a id="sym-14676"></a>

## TryUpdateTemplateRefAsync

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 175 · method

```
TryUpdateTemplateRefAsync(TemplateId templateRefId, List<UpdateStepStateRequest>? stepStates = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Attempts to update a stream template ref
</summary>
<param name="templateRefId">The template ref to update</param>
<param name="stepStates">The stream states to update, pass an empty list to clear all step states, otherwise will be a partial update based on included step updates</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns></returns>
```

<a id="sym-14677"></a>

## TryUpdatePauseStateAsync

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 525 · method

```
TryUpdatePauseStateAsync(this IStream? stream, DateTime? newPausedUntil = null, string? newPauseComment = null, CancellationToken cancellationToken = default)
```

AST · строки 525–536

```
527 Цикл — for (; stream != null; stream = await stream.RefreshAsync(cancellationToken))
529   Объявляет — IStream? newStream = await stream.TryUpdatePauseStateAsync(newPausedUntil, newPauseComment, cancellationToken);
530   Если newStream != null
532     Возвращает newStream
535 Возвращает null
```

<a id="sym-14678"></a>

## TryUpdateScheduleTriggerAsync

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 549 · method

```
TryUpdateScheduleTriggerAsync(this IStream stream, TemplateId templateRefId, DateTime? lastTriggerTimeUtc = null, CommitIdWithOrder? lastTriggerCommitId = null, List<JobId>? addJobs = null, List<JobId>? removeJobs = null, CancellationToken cancellationToken = default)
```

AST · строки 549–584

```
551 Объявляет — IStream? newStream = stream;
552 Цикл с условием — while (newStream != null)
554   Объявляет — ITemplateRef? templateRef;
555   Если !newStream.Templates.TryGetValue(templateRefId, out templateRef)
557     Выходит из ближайшего цикла или switch — break;
559   Если templateRef.Schedule == null
561     Выходит из ближайшего цикла или switch — break;
564   Объявляет — IEnumerable<JobId> newActiveJobs = templateRef.Schedule.ActiveJobs;
565   Если removeJobs != null
567     Записывает в newActiveJobs значение newActiveJobs.Except(removeJobs)
569   Если addJobs != null
571     Записывает в newActiveJobs значение newActiveJobs.Union(addJobs)
574   Записывает в newStream значение await newStream.TryUpdateScheduleTriggerAsync(templateRefId, lastTriggerTimeUtc, lastTriggerCommitId, [.. newActiveJobs], cancellationToken)
576   Если newStream != null
578     Возвращает newStream
581   Записывает в newStream значение await stream.RefreshAsync(cancellationToken)
583 Возвращает null
```

<a id="sym-14679"></a>

## IsPaused

Source/Programs/Shared/EpicGames.Horde/Streams/IStream.cs, строка 592 · method

```
IsPaused(this IStream stream, DateTime currentTime)
```

AST · строки 592–595

```
594 Возвращает stream.PausedUntil != null && stream.PausedUntil > currentTime
```

<a id="sym-14680"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Streams/IStreamCollection.cs, строка 20 · method

```
GetAsync(StreamId id, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a stream by ID
</summary>
<param name="id">The stream identifier</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>The stream document</returns>
```

<a id="sym-14681"></a>

## StreamId

Source/Programs/Shared/EpicGames.Horde/Streams/StreamId.cs, строка 18 · method

```
StreamId(StringId Id)
```

AST · строки 18–32

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-14682"></a>

## GetStreamResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 125 · method

```
GetStreamResponse(IStream stream, List<GetTemplateRefResponse> templates)
```

Границы Ctags · строки 125–146

```
127 Записывает в Id значение stream.Id
128 Записывает в ProjectId значение stream.ProjectId
129 Записывает в Name значение stream.Name
130 Записывает в ConfigPath значение stream.ConfigPath ?? String.Empty
131 Записывает в ConfigRevision значение stream.ConfigRevision
132 Записывает в Order значение stream.Order
133 Записывает в NotificationChannel значение stream.NotificationChannel
134 Записывает в NotificationChannelFilter значение stream.NotificationChannelFilter
135 Записывает в TriageChannel значение stream.TriageChannel
136 Записывает в DefaultPreflightTemplate значение stream.DefaultPreflight?.TemplateId?.ToString()
137 Записывает в DefaultPreflight значение (stream.DefaultPreflight == null) ? null : new DefaultPreflightMessage(stream.DefaultPreflight)
138 Записывает в Tabs значение stream.Tabs.ConvertAll(x => new GetStreamTabResponse(x))
139 Записывает в AgentTypes значение stream.AgentTypes.ToDictionary(x => x.Key, x => new GetAgentTypeResponse(x.Value))
140 Записывает в WorkspaceTypes значение stream.WorkspaceTypes.ToDictionary(x => x.Key, x => new GetWorkspaceTypeResponse(x.Value))
141 Записывает в Templates значение templates
142 Записывает в Workflows значение stream.Workflows.ConvertAll(x => new GetWorkflowResponse(x))
143 Записывает в Aliases значение [.. stream.Aliases.Select(x => new GetStreamAliasResponse(x))]
144 Записывает в PausedUntil значение stream.PausedUntil
145 Записывает в PauseComment значение stream.PauseComment
```

<a id="sym-14683"></a>

## GetStreamAliasResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 164 · method

```
GetStreamAliasResponse()
```

Границы Ctags · строки 164–168

```
166 Записывает в Name значение String.Empty
167 Записывает в Templates значение []
```

<a id="sym-14684"></a>

## GetStreamAliasResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 174 · method

```
GetStreamAliasResponse(IStreamAlias alias)
```

Границы Ctags · строки 174–178

```
176 Записывает в Name значение alias.Name
177 Записывает в Templates значение [.. alias.Templates]
```

<a id="sym-14685"></a>

## DefaultPreflightMessage

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 196 · method

```
DefaultPreflightMessage()
```

Границы Ctags · строки 196–197

```
197 Пустое тело функции.
```

<a id="sym-14686"></a>

## DefaultPreflightMessage

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 202 · method

```
DefaultPreflightMessage(IDefaultPreflight other)
```

Границы Ctags · строки 202–206

```
204 Записывает в TemplateId значение other.TemplateId
205 Записывает в Change значение (other.Change == null) ? null : new ChangeQueryMessage(other.Change)
```

<a id="sym-14687"></a>

## GetStreamTabResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 244 · method

```
GetStreamTabResponse()
```

Границы Ctags · строки 244–248

```
246 Записывает в Title значение String.Empty
247 Записывает в Type значение String.Empty
```

<a id="sym-14688"></a>

## GetStreamTabResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 253 · method

```
GetStreamTabResponse(IStreamTab other)
```

Границы Ctags · строки 253–263

```
255 Записывает в Title значение other.Title
256 Записывает в Type значение other.Type
257 Записывает в Style значение other.Style
258 Записывает в ShowNames значение other.ShowNames
259 Записывает в ShowPreflights значение other.ShowPreflights
260 Записывает в JobNames значение other.JobNames?.ToList()
261 Записывает в Templates значение other.Templates?.ToList()
262 Записывает в Columns значение other.Columns?.ConvertAll(x => new GetStreamTabColumnResponse(x))
```

<a id="sym-14689"></a>

## GetStreamTabColumnResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 289 · method

```
GetStreamTabColumnResponse()
```

Границы Ctags · строки 289–292

```
291 Записывает в Heading значение String.Empty
```

<a id="sym-14690"></a>

## GetStreamTabColumnResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 297 · method

```
GetStreamTabColumnResponse(IStreamTabColumn other)
```

Границы Ctags · строки 297–304

```
299 Записывает в Type значение other.Type
300 Записывает в Heading значение other.Heading
301 Записывает в Category значение other.Category
302 Записывает в Parameter значение other.Parameter
303 Записывает в RelativeWidth значение other.RelativeWidth
```

<a id="sym-14691"></a>

## GetAgentTypeResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 335 · method

```
GetAgentTypeResponse()
```

Границы Ctags · строки 335–336

```
336 Пустое тело функции.
```

<a id="sym-14692"></a>

## GetAgentTypeResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 341 · method

```
GetAgentTypeResponse(IAgentType other)
```

Границы Ctags · строки 341–347

```
343 Записывает в Pool значение other.Pool
344 Записывает в Workspace значение other.Workspace
345 Записывает в TempStorageDir значение other.TempStorageDir
346 Записывает в Environment значение other.Environment?.ToDictionary()
```

<a id="sym-14693"></a>

## GetWorkspaceTypeResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 396 · method

```
GetWorkspaceTypeResponse()
```

Границы Ctags · строки 396–397

```
397 Пустое тело функции.
```

<a id="sym-14694"></a>

## GetWorkspaceTypeResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 402 · method

```
GetWorkspaceTypeResponse(IWorkspaceType other)
```

Границы Ctags · строки 402–416

```
404 Записывает в Cluster значение other.Cluster
405 Записывает в ServerAndPort значение other.ServerAndPort
406 Записывает в UserName значение other.UserName
407 Записывает в Identifier значение other.Identifier
408 Записывает в Stream значение other.Stream
409 Записывает в View значение other.View?.ToList()
410 Записывает в Incremental значение other.Incremental
411 Записывает в UseAutoSdk значение other.UseAutoSdk
412 Записывает в AutoSdkView значение other.AutoSdkView?.ToList()
413 Записывает в Method значение other.Method
414 Записывает в MinScratchSpace значение other.MinScratchSpace
415 Записывает в ConformDiskFreeSpace значение other.ConformDiskFreeSpace
```

<a id="sym-14695"></a>

## GetTemplateStepStateResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 442 · method

```
GetTemplateStepStateResponse()
```

Границы Ctags · строки 442–444

```
443 Пустое тело функции.
```

<a id="sym-14696"></a>

## GetTemplateStepStateResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 449 · method

```
GetTemplateStepStateResponse(ITemplateStep state, GetThinUserInfoResponse? pausedByUserInfo)
```

Границы Ctags · строки 449–454

```
451 Записывает в Name значение state.Name
452 Записывает в PauseTimeUtc значение state.PauseTimeUtc
453 Записывает в PausedByUserInfo значение pausedByUserInfo
```

<a id="sym-14697"></a>

## GetTemplateRefResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 531 · method

```
GetTemplateRefResponse(TemplateId id, ITemplateRef templateRef, ITemplate template, List<GetTemplateStepStateResponse>? stepStates, TimeZoneInfo schedulerTimeZone, bool canRun)
```

Границы Ctags · строки 531–545

```
534 Записывает в Id значение id.ToString()
535 Записывает в Hash значение template.Hash.ToString()
536 Записывает в ShowUgsBadges значение templateRef.ShowUgsBadges
537 Записывает в ShowUgsAlerts значение templateRef.ShowUgsAlerts
538 Записывает в NotificationChannel значение templateRef.NotificationChannel
539 Записывает в NotificationChannelFilter значение templateRef.NotificationChannelFilter
540 Записывает в Schedule значение (templateRef.Schedule != null) ? new GetScheduleResponse(templateRef.Schedule, schedulerTimeZone) : null
541 Записывает в ChainedJobs значение (templateRef.ChainedJobs != null && templateRef.ChainedJobs.Count > 0) ? templateRef.ChainedJobs.ConvertAll(x => new GetChainedJobTemplateResponse(x)) : null
542 Записывает в StepStates значение stepStates
543 Записывает в DefaultChange значение templateRef.DefaultChange?.ConvertAll(x => new ChangeQueryMessage(x))
544 Записывает в CanRun значение canRun
```

<a id="sym-14698"></a>

## GetChainedJobTemplateResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 565 · method

```
GetChainedJobTemplateResponse()
```

Границы Ctags · строки 565–568

```
567 Записывает в Trigger значение String.Empty
```

<a id="sym-14699"></a>

## GetChainedJobTemplateResponse

Source/Programs/Shared/EpicGames.Horde/Streams/StreamMessages.cs, строка 573 · method

```
GetChainedJobTemplateResponse(IChainedJobTemplate other)
```

Границы Ctags · строки 573–578

```
575 Записывает в Trigger значение other.Trigger
576 Записывает в TemplateId значение other.TemplateId
577 Записывает в UseDefaultChangeForTemplate значение other.UseDefaultChangeForTemplate
```

<a id="sym-14700"></a>

## StringId

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 57 · method

```
StringId(string text)
```

Границы Ctags · строки 57–60

```
59 Пустое тело функции.
```

<a id="sym-14701"></a>

## StringId

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 66 · method

```
StringId(Utf8String text)
```

Границы Ctags · строки 66–74

```
68 Объявляет — StringId id;
69 Если !TryParse(text, out id, out string? errorMessage)
71   Выбрасывает исключение — throw new ArgumentException(errorMessage, nameof(text));
73 Записывает в Text значение id.Text
```

<a id="sym-14702"></a>

## StringId

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 82 · method

```
StringId(Utf8String text, Validate validate)
```

Границы Ctags · строки 82–85

```
84 Записывает в Text значение text
```

<a id="sym-14703"></a>

## Sanitize

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 97 · method

```
Sanitize(string text)
```

AST · строки 97–135

```
99 Объявляет — StringBuilder result = new();
100 Цикл — for (int idx = 0; idx < text.Length && result.Length < MaxLength; idx++)
102   Объявляет — char character = (char)text[idx];
103   Если character >= 'A' && character <= 'Z'
105     Вызывает result.Append((char)('a' + (character - 'A')))
107   Иначе
107     Если character == '.'
109       Если result.Length > 0
111         Если result[^1] == '-'
113           Записывает в result[^1] значение character
116         Иначе
117           Вызывает result.Append(character)
121     Иначе
121       Если IsValidCharacter(character)
123         Вызывает result.Append(character)
125       Иначе
125         Если result.Length > 0 && result[^1] != '-' && result[^1] != '.'
127           Вызывает result.Append('-')
130 Цикл с условием — while (result.Length > 0 && (result[^1] == '-' || result[^1] == '.'))
132   Вызывает result.Remove(result.Length - 1, 1)
134 Возвращает new StringId(new Utf8String(result.ToString()), Validate.None)
```

<a id="sym-14704"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 143 · method

```
TryParse(string text, out StringId id)
```

AST · строки 143–144

```
144 Результат выражения — TryParse(new Utf8String(text), out id, out _)
```

<a id="sym-14705"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 153 · method

```
TryParse(string text, out StringId id, [NotNullWhen(false)] out string? errorMessage)
```

AST · строки 153–154

```
154 Результат выражения — TryParse(new Utf8String(text), out id, out errorMessage)
```

<a id="sym-14706"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 162 · method

```
TryParse(Utf8String text, out StringId id)
```

AST · строки 162–163

```
163 Результат выражения — TryParse(text, out id, out _)
```

<a id="sym-14707"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 172 · method

```
TryParse(Utf8String text, out StringId id, [NotNullWhen(false)] out string? errorMessage)
```

AST · строки 172–175

```
174 Возвращает TryParse(text, MaxLength, out id, out errorMessage)
```

<a id="sym-14708"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 185 · method

```
TryParse(Utf8String text, int maxLength, out StringId id, [NotNullWhen(false)] out string? errorMessage)
```

AST · строки 185–223

```
187 Если text.Length > maxLength
189   Записывает в id значение default
190   Записывает в errorMessage значение $"Id '{text}' is longer than {maxLength} characters"
191   Возвращает false
194 Если text.Length > 0 && (text[0] == '.' || text[^1] == '.')
196   Записывает в id значение default
197   Записывает в errorMessage значение $"'{text}' is not a valid id (cannot start or end with a period)"
198   Возвращает false
201 Цикл — for (int idx = 0; idx < text.Length; idx++)
203   Объявляет — byte character = text[idx];
204   Если !IsValidCharacter(character)
206     Если character >= 'A' && character <= 'Z'
208       Записывает в text значение ToLower(text)
211     Иначе
212       Записывает в id значение default
213       Записывает в errorMessage значение $"'{text}' is not a valid id (character '{(char)character}' is not allowed)"
214       Возвращает false
220 Записывает в id значение new StringId(text, Validate.None)
221 Записывает в errorMessage значение null
222 Возвращает true
```

<a id="sym-14709"></a>

## ToLower

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 230 · method

```
ToLower(Utf8String text)
```

AST · строки 230–243

```
232 Объявляет — byte[] output = new byte[text.Length];
233 Цикл — for (int idx = 0; idx < text.Length; idx++)
235   Объявляет — byte character = text[idx];
236   Если character >= 'A' && character <= 'Z'
238     Записывает в character значение (byte)((character - 'A') + 'a')
240   Записывает в output[idx] значение character
242 Возвращает new Utf8String(output)
```

<a id="sym-14710"></a>

## IsValidCharacter

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 250 · method

```
IsValidCharacter(char character)
```

AST · строки 250–250

```
250 Результат выражения — character <= 0x7f && IsValidCharacter((byte)character)
```

<a id="sym-14711"></a>

## IsValidCharacter

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 257 · method

```
IsValidCharacter(byte character)
```

AST · строки 257–272

```
259 Если character >= 'a' && character <= 'z'
261   Возвращает true
263 Если character >= '0' && character <= '9'
265   Возвращает true
267 Если character == '-' || character == '_' || character == '.'
269   Возвращает true
271 Возвращает false
```

<a id="sym-14712"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 278 · method

```
GetHashCode()
```

AST · строки 278–278

```
278 Результат выражения — Text.GetHashCode()
```

<a id="sym-14713"></a>

## Equals

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 284 · method

```
Equals(string? other)
```

AST · строки 284–284

```
284 Результат выражения — other != null && Equals(other.AsMemory())
```

<a id="sym-14714"></a>

## Equals

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 287 · method

```
Equals(ReadOnlyMemory<char> other)
```

AST · строки 287–302

```
289 Объявляет — ReadOnlySpan<char> span = other.Span;
290 Если span.Length != Text.Length
292   Возвращает false
294 Цикл — for (int idx = 0; idx < Text.Length; idx++)
296   Если span[idx] != Text[idx]
298     Возвращает false
301 Возвращает true
```

<a id="sym-14715"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 305 · method

```
ToString()
```

AST · строки 305–305

```
305 Результат выражения — Text.ToString()
```

<a id="sym-14716"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 313 · method

```
operator ==(StringId left, StringId right)
```

Комментарий исходника

```
<summary>
Compares two string ids for equality
</summary>
<param name="left">The first string id</param>
<param name="right">Second string id</param>
<returns>True if the two string ids are equal</returns>
```

<a id="sym-14717"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 321 · method

```
operator !=(StringId left, StringId right)
```

Комментарий исходника

```
<summary>
Compares two string ids for inequality
</summary>
<param name="left">The first string id</param>
<param name="right">Second string id</param>
<returns>True if the two string ids are not equal</returns>
```

<a id="sym-14718"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 330 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 330–330

```
330 Результат выражения — new(new Utf8String(reader.GetUtf8String().ToArray()))
```

<a id="sym-14719"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/StringId.cs, строка 333 · method

```
Write(Utf8JsonWriter writer, StringId value, JsonSerializerOptions options)
```

AST · строки 333–333

```
333 Результат выражения — writer.WriteStringValue(value.Span)
```

<a id="sym-14720"></a>

## ToStringId

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 23 · method

```
ToStringId(T value)
```

Явное объявление · строки 23–23

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14721"></a>

## FromStringId

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 28 · method

```
FromStringId(StringId id)
```

Явное объявление · строки 28–28

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-14722"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 56 · method

```
Read(CbField field)
```

AST · строки 56–59

```
58 Возвращает _converter.FromStringId(new StringId(new Utf8String(field.AsString())))
```

<a id="sym-14723"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 62 · method

```
Write(CbWriter writer, TValue value)
```

AST · строки 62–65

```
64 Вызывает writer.WriteStringValue(_converter.ToStringId(value).ToString())
```

<a id="sym-14724"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 68 · method

```
WriteNamed(CbWriter writer, CbFieldName name, TValue value)
```

AST · строки 68–71

```
70 Вызывает writer.WriteString(name, _converter.ToStringId(value).ToString())
```

<a id="sym-14725"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 127 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 127–128

```
128 Результат выражения — _converter.FromStringId(new StringId(new Utf8String(reader.GetUtf8String().ToArray())))
```

<a id="sym-14726"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 131 · method

```
Write(Utf8JsonWriter writer, TValue value, JsonSerializerOptions options)
```

AST · строки 131–132

```
132 Результат выражения — writer.WriteStringValue(_converter.ToStringId(value).Span)
```

<a id="sym-14727"></a>

## ReadAsPropertyName

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 135 · method

```
ReadAsPropertyName(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 135–136

```
136 Результат выражения — Read(ref reader, typeToConvert, options)
```

<a id="sym-14728"></a>

## WriteAsPropertyName

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 139 · method

```
WriteAsPropertyName(Utf8JsonWriter writer, TValue value, JsonSerializerOptions options)
```

AST · строки 139–140

```
140 Результат выражения — writer.WritePropertyName(_converter.ToStringId(value).Span)
```

<a id="sym-14729"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Horde/StringIdConverter.cs, строка 152 · method

```
CreateConverter(Type type, JsonSerializerOptions options)
```

AST · строки 152–160

```
154 Объявляет — StringIdConverterAttribute? attribute = type.GetCustomAttribute<StringIdConverterAttribute>();
155 Если attribute == null
157   Возвращает null
159 Возвращает (JsonConverter?)Activator.CreateInstance(typeof(StringIdJsonConverter<,>).MakeGenericType(type, attribute.ConverterType))
```

<a id="sym-14730"></a>

## GetHashAsync

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 32 · method

```
GetHashAsync(FileReference file, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 32–54

```
34 Защищённый блок — try
36   Если file.HasExtension(".exe") || file.HasExtension(".dll")
38     Возвращает GetExeHashAsync(file, cancellationToken)
40   Иначе
40     Если file.HasExtension(".pdb")
42       Возвращает Task.FromResult<string?>(GetPdbHash(file))
45     Иначе
46       Возвращает Task.FromResult<string?>(null)
49   Обработчик исключения — catch (Exception ex)
51     Вызывает logger.LogError(ex, "Unable to get hash for {File}: {Message}", file, ex.Message)
52     Возвращает Task.FromResult<string?>(null)
```

<a id="sym-14731"></a>

## GetExeHashAsync

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 63 · method

```
GetExeHashAsync(FileReference file, CancellationToken cancellationToken)
```

AST · строки 63–110

```
65 Объявляет — using FileStream stream = FileReference.Open(file, FileMode.Open, FileAccess.Read, FileShare.Read | FileShare.Delete);
68 Объявляет — const int SizeOf_IMAGE_DOS_HEADER = 64;
69 Объявляет — const int OffsetOf_IMAGE_DOS_HEADER_Magic = 0;
70 Объявляет — const int OffsetOf_IMAGE_DOS_HEADER_LfaNew = 0x3c;
72 Объявляет — byte[] dosHeader = new byte[SizeOf_IMAGE_DOS_HEADER];
73 Если await stream.ReadAsync(dosHeader, 0, dosHeader.Length, cancellationToken) != dosHeader.Length
75   Возвращает null
78 Объявляет — ushort magic = BinaryPrimitives.ReadUInt16LittleEndian(dosHeader.AsSpan(OffsetOf_IMAGE_DOS_HEADER_Magic));
79 Если magic != (ushort)('M' | ('Z' << 8))
81   Возвращает null
84 Объявляет — uint lfaNew = BinaryPrimitives.ReadUInt32LittleEndian(dosHeader.AsSpan(OffsetOf_IMAGE_DOS_HEADER_LfaNew));
85 Вызывает stream.Seek(lfaNew, SeekOrigin.Begin)
88 Объявляет — const int SizeOf_IMAGE_NT_HEADERS = 84;
89 Объявляет — const int OffsetOf_IMAGE_NT_HEADERS_Signature = 0;
90 Объявляет — const int OffsetOf_IMAGE_NT_HEADERS_TimeDateStamp = 8;
91 Объявляет — const int OffsetOf_IMAGE_NT_HEADERS_SizeOfImage = 80;
93 Объявляет — byte[] ntHeader = new byte[SizeOf_IMAGE_NT_HEADERS];
94 Если await stream.ReadAsync(ntHeader, 0, ntHeader.Length, cancellationToken) != ntHeader.Length
96   Возвращает null
99 Объявляет — uint signature = BinaryPrimitives.ReadUInt16LittleEndian(ntHeader.AsSpan(OffsetOf_IMAGE_NT_HEADERS_Signature));
100 Если signature != (uint)('P' | ('E' << 8))
102   Возвращает null
105 Объявляет — uint timeDateStamp = BinaryPrimitives.ReadUInt32LittleEndian(ntHeader.AsSpan(OffsetOf_IMAGE_NT_HEADERS_TimeDateStamp));
106 Объявляет — uint sizeOfImage = BinaryPrimitives.ReadUInt32LittleEndian(ntHeader.AsSpan(OffsetOf_IMAGE_NT_HEADERS_SizeOfImage));
109 Возвращает $"{timeDateStamp:X}{sizeOfImage:X}"
```

<a id="sym-14732"></a>

## GetPdbHash

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 128 · method

```
GetPdbHash(FileReference file)
```

AST · строки 128–162

```
130 Объявляет — using FileStream stream = FileReference.Open(file, FileMode.Open, FileAccess.Read, FileShare.Read | FileShare.Delete);
131 Объявляет — using MemoryMappedFile memoryMappedFile = MemoryMappedFile.CreateFromFile(stream, null, stream.Length, MemoryMappedFileAccess.Read, HandleInheritability.None, false);
132 Объявляет — using MemoryMappedView memoryMappedView = new(memoryMappedFile, 0, stream.Length, MemoryMappedFileAccess.Read);
135 Объявляет — Span<byte> header = memoryMappedView.GetMemory(0, 4).Span.Slice(0, 4);
136 Если header.SequenceEqual(s_portablePdbSignature.Span)
138   Возвращает null
142 Объявляет — MsfFile msfFile = new(memoryMappedView);
145 Объявляет — const int PdbStream = 1;
147 Объявляет — ReadOnlySpan<byte> firstPdbPage = msfFile.GetStreamData(PdbStream, 0);
148 Объявляет — Guid guid = new(firstPdbPage.Slice(12, 16));
149 Объявляет — string result = guid.ToString("N").ToUpperInvariant();
152 Объявляет — const int DbiStream = 3;
154 Объявляет — ReadOnlySpan<byte> firstDbiPage = msfFile.GetStreamData(DbiStream, 0);
155 Если firstDbiPage.Length > 0
157   Объявляет — int age = BinaryPrimitives.ReadInt32LittleEndian(firstDbiPage.Slice(8));
158   Обновляет result операцией += с $"{age:X}"
161 Возвращает result
```

<a id="sym-14733"></a>

## MsfStream

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 168 · method

```
MsfStream(int Length, int DirectoryPagesIdx)
```

Явное объявление · строки 168–168

```
168 Первичный конструктор типа MsfStream. При создании экземпляра передаются параметры (int Length, int DirectoryPagesIdx). Вид объявления — record_declaration.
```

<a id="sym-14734"></a>

## MsfFile

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 176 · method

```
MsfFile(MemoryMappedView memoryMappedView)
```

Границы Ctags · строки 176–242

```
178 Записывает в _memoryMappedView значение memoryMappedView
181 Объявляет — const int SizeOf_BIGMSF_HDR = 0x20 + (5 * 4);
182 Объявляет — const int OffsetOf_BIGMSF_HDR_Magic = 0;
183 Объявляет — const int OffsetOf_BIGMSF_HDR_PageSize = 32;
184 Объявляет — const int OffsetOf_BIGMSF_HDR_NumPages = 40;
185 Объявляет — const int OffsetOf_BIGMSF_HDR_NumDirectoryBytes = 44;
187 Объявляет — Span<byte> header = memoryMappedView.GetMemory(0, SizeOf_BIGMSF_HDR).Span.Slice(0, SizeOf_BIGMSF_HDR);
188 Если !header.Slice(OffsetOf_BIGMSF_HDR_Magic, s_msfSignature.Length).SequenceEqual(s_msfSignature)
190   Выбрасывает исключение — throw new InvalidDataException($"Invalid signature for PDB file");
193 Записывает в _pageSize значение BinaryPrimitives.ReadInt32LittleEndian(header.Slice(OffsetOf_BIGMSF_HDR_PageSize))
194 Записывает в _numPages значение BinaryPrimitives.ReadInt32LittleEndian(header.Slice(OffsetOf_BIGMSF_HDR_NumPages))
198 Объявляет — int streamDirectorySize = BinaryPrimitives.ReadInt32LittleEndian(header.Slice(OffsetOf_BIGMSF_HDR_NumDirectoryBytes));
201 Объявляет — int numStreamDirectoryPages = GetPageCount(streamDirectorySize);
202 Объявляет — int numStreamDirectoryMacroPages = GetPageCount(numStreamDirectoryPages * sizeof(int));
203 Объявляет — Span<int> streamDirectoryMacroPages = MemoryMarshal.Cast<byte, int>(memoryMappedView.GetMemory(SizeOf_BIGMSF_HDR, numStreamDirectoryMacroPages * sizeof(int)).Span);
206 Записывает в _streamDirectoryPages значение new int[numStreamDirectoryPages]
208 Объявляет — int pageIdx = 0;
209 Цикл — for (int macroPageIdx = 0; macroPageIdx < numStreamDirectoryMacroPages; macroPageIdx++)
211   Объявляет — ReadOnlySpan<byte> macroPage = GetPage(streamDirectoryMacroPages[macroPageIdx]);
212   Цикл — for (; macroPage.Length > 0 && pageIdx < _streamDirectoryPages.Length; pageIdx++)
214     Записывает в _streamDirectoryPages[pageIdx] значение BinaryPrimitives.ReadInt32LittleEndian(macroPage)
215     Записывает в macroPage значение macroPage.Slice(sizeof(int))
220 Объявляет — int directoryPage = 0;
221 Объявляет — ReadOnlySpan<int> directoryData = GetDirectoryPage(directoryPage);
223 Объявляет — int numStreams = directoryData[0];
224 Записывает в directoryData значение directoryData.Slice(1)
226 Записывает в _streams значение new MsfStream[numStreams]
228 Объявляет — int nextDirectoryOffset = 1 + numStreams;
229 Цикл — for (int streamIdx = 0; streamIdx < numStreams; streamIdx++)
231   Если directoryData.Length == 0
233     Операция — directoryPage++
234     Записывает в directoryData значение GetDirectoryPage(directoryPage)
237   Объявляет — int streamSize = directoryData[0];
238   Записывает в _streams[streamIdx] значение new MsfStream(streamSize, nextDirectoryOffset)
239   Обновляет nextDirectoryOffset операцией += с GetPageCount(streamSize)
240   Записывает в directoryData значение directoryData.Slice(1)
```

<a id="sym-14735"></a>

## GetPageCount

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 244 · method

```
GetPageCount(int numBytes)
```

AST · строки 244–245

```
245 Результат выражения — (numBytes + (_pageSize - 1)) / _pageSize
```

<a id="sym-14736"></a>

## GetStreamData

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 247 · method

```
GetStreamData(int streamIdx, int offset)
```

AST · строки 247–252

```
249 Объявляет — int streamPageIdx = offset / _pageSize;
250 Объявляет — int streamPagePos = offset % _pageSize;
251 Возвращает GetStreamPage(streamIdx, streamPageIdx).Slice(streamPagePos)
```

<a id="sym-14737"></a>

## GetStreamDirectoryData

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 254 · method

```
GetStreamDirectoryData(int offset)
```

AST · строки 254–259

```
256 Объявляет — int pageIdx = (int)(offset / (_pageSize / sizeof(int)));
257 Объявляет — int pagePos = (int)(offset % (_pageSize / sizeof(int)));
258 Возвращает GetDirectoryPage(pageIdx).Slice(pagePos)
```

<a id="sym-14738"></a>

## GetPage

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 261 · method

```
GetPage(int pageIdx)
```

AST · строки 261–266

```
263 Вызывает Debug.Assert(pageIdx < _numPages)
265 Возвращает _memoryMappedView.GetMemory((long)pageIdx * _pageSize, _pageSize).Span
```

<a id="sym-14739"></a>

## GetStreamPage

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 268 · method

```
GetStreamPage(int streamIdx, int pageIdx)
```

AST · строки 268–272

```
270 Объявляет — ReadOnlySpan<int> pages = GetStreamDirectoryData(_streams[streamIdx].DirectoryPagesIdx + pageIdx);
271 Возвращает GetPage(pages[0])
```

<a id="sym-14740"></a>

## GetDirectoryPage

Source/Programs/Shared/EpicGames.Horde/Symbols/SymStore.cs, строка 274 · method

```
GetDirectoryPage(int directoryPageIdx)
```

AST · строки 274–278

```
276 Объявляет — int pageIdx = _streamDirectoryPages[directoryPageIdx];
277 Возвращает MemoryMarshal.Cast<byte, int>(GetPage(pageIdx))
```

<a id="sym-14741"></a>

## SymbolStoreId

Source/Programs/Shared/EpicGames.Horde/Symbols/SymbolStoreId.cs, строка 17 · method

```
SymbolStoreId(StringId Id)
```

AST · строки 17–31

```
22 Инициализирует — : this(new StringId(id))
23 Пустое тело функции.
```

<a id="sym-14742"></a>

## MetricId

Source/Programs/Shared/EpicGames.Horde/Telemetry/Metrics/MetricId.cs, строка 18 · method

```
MetricId(StringId Id)
```

AST · строки 18–32

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-14743"></a>

## TelmetryViewId

Source/Programs/Shared/EpicGames.Horde/Telemetry/TelemetryMessages.cs, строка 286 · method

```
TelmetryViewId(StringId Id)
```

AST · строки 286–300

```
291 Инициализирует — : this(new StringId(id))
292 Пустое тело функции.
```

<a id="sym-14744"></a>

## TelemetryStoreId

Source/Programs/Shared/EpicGames.Horde/Telemetry/TelemetryStoreId.cs, строка 18 · method

```
TelemetryStoreId(StringId Id)
```

AST · строки 18–37

```
28 Инициализирует — : this(new StringId(id))
29 Пустое тело функции.
```

<a id="sym-14745"></a>

## Tool

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 41 · method

```
Tool(HttpToolCollection collection, GetToolResponse response)
```

Границы Ctags · строки 41–45

```
43 Записывает в _response значение response
44 Записывает в _deployments значение response.Deployments.ConvertAll(x => new ToolDeployment(collection, _response.Id, x))
```

<a id="sym-14746"></a>

## Authorize

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 47 · method

```
Authorize(AclAction action, ClaimsPrincipal principal)
```

AST · строки 47–48

```
48 Результат выражения — throw new NotImplementedException()
```

<a id="sym-14747"></a>

## CreateDeploymentAsync

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 50 · method

```
CreateDeploymentAsync(ToolDeploymentConfig options, Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 50–51

```
51 Результат выражения — throw new NotImplementedException()
```

<a id="sym-14748"></a>

## CreateDeploymentAsync

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 53 · method

```
CreateDeploymentAsync(ToolDeploymentConfig options, HashedBlobRefValue target, CancellationToken cancellationToken = default)
```

AST · строки 53–54

```
54 Результат выражения — throw new NotImplementedException()
```

<a id="sym-14749"></a>

## GetStorageBackend

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 56 · method

```
GetStorageBackend()
```

AST · строки 56–57

```
57 Результат выражения — throw new NotImplementedException()
```

<a id="sym-14750"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 59 · method

```
GetStorageNamespace()
```

AST · строки 59–60

```
60 Результат выражения — throw new NotImplementedException()
```

<a id="sym-14751"></a>

## ToolDeployment

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 83 · method

```
ToolDeployment(HttpToolCollection collection, ToolId toolId, GetToolDeploymentResponse response)
```

Границы Ctags · строки 83–88

```
85 Записывает в _collection значение collection
86 Записывает в _toolId значение toolId
87 Записывает в _response значение response
```

<a id="sym-14752"></a>

## IToolDeployment.UpdateAsync

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 93 · method

```
IToolDeployment.UpdateAsync(ToolDeploymentState state, CancellationToken cancellationToken)
```

AST C# · строки 93–94

```
94 Результат выражения — throw new NotImplementedException()
```

<a id="sym-14753"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 106 · method

```
GetAsync(ToolId id, CancellationToken cancellationToken = default)
```

AST · строки 106–111

```
108 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
109 Объявляет — GetToolResponse response = await hordeHttpClient.GetToolAsync(id, cancellationToken);
110 Возвращает new Tool(this, response)
```

<a id="sym-14754"></a>

## GetAllAsync

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 114 · method

```
GetAllAsync(CancellationToken cancellationToken = default)
```

AST · строки 114–130

```
116 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
117 Объявляет — GetToolsSummaryResponse responses = await hordeHttpClient.GetToolsAsync(cancellationToken);
119 Объявляет — List<ITool> tools = [];
120 Перебор — foreach (GetToolSummaryResponse response in responses.Tools)
122   Объявляет — ITool? tool = await GetAsync(response.Id, cancellationToken);
123   Если tool != null
125     Вызывает tools.Add(tool)
129 Возвращает tools
```

<a id="sym-14755"></a>

## Open

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 132 · method

```
Open(ToolId toolId, BlobLocator locator)
```

AST · строки 132–136

```
134 Объявляет — IStorageNamespace store = _hordeClient.GetStorageNamespace(toolId);
135 Возвращает store.CreateBlobRef<DirectoryNode>(locator)
```

<a id="sym-14756"></a>

## OpenZipStreamAsync

Source/Programs/Shared/EpicGames.Horde/Tools/HttpToolCollection.cs, строка 138 · method

```
OpenZipStreamAsync(ToolId id, ToolDeploymentId deploymentId, CancellationToken cancellationToken = default)
```

AST · строки 138–142

```
140 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
141 Возвращает await hordeHttpClient.GetToolDeploymentZipAsync(id, deploymentId, cancellationToken)
```

<a id="sym-14757"></a>

## Authorize

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 93 · method

```
Authorize(AclAction action, ClaimsPrincipal principal)
```

Комментарий исходника

```
<summary>
Authorize a user to perform a particular action
</summary>
<param name="action">Action the user is trying to perform</param>
<param name="principal">Identity of the user trying to perform the action</param>
```

<a id="sym-14758"></a>

## CreateDeploymentAsync

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 102 · method

```
CreateDeploymentAsync(ToolDeploymentConfig options, Stream stream, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Adds a new deployment to the given tool. The new deployment will replace the current active deployment.
</summary>
<param name="options">Options for the new deployment</param>
<param name="stream">Stream containing the tool data</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Updated tool document, or null if it does not exist</returns>
```

<a id="sym-14759"></a>

## CreateDeploymentAsync

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 111 · method

```
CreateDeploymentAsync(ToolDeploymentConfig options, HashedBlobRefValue target, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Adds a new deployment to the given tool. The new deployment will replace the current active deployment.
</summary>
<param name="options">Options for the new deployment</param>
<param name="target">Path to the root node containing the tool data</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Updated tool document, or null if it does not exist</returns>
```

<a id="sym-14760"></a>

## GetStorageBackend

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 116 · method

```
GetStorageBackend()
```

Комментарий исходника

```
<summary>
Gets the storage backend for this tool
</summary>
```

<a id="sym-14761"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 121 · method

```
GetStorageNamespace()
```

Комментарий исходника

```
<summary>
Gets the storage namespace for this particular tool
</summary>
```

<a id="sym-14762"></a>

## UpdateAsync

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 180 · method

```
UpdateAsync(ToolDeploymentState state, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Updates the state of the current deployment
</summary>
<param name="state">New state of the deployment</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns></returns>
```

<a id="sym-14763"></a>

## OpenZipStreamAsync

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 187 · method

```
OpenZipStreamAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Opens a stream to the data for a particular deployment
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Stream for the data</returns>
```

<a id="sym-14764"></a>

## GetCurrentDeployment

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 219 · method

```
GetCurrentDeployment(this ITool tool, double phase, DateTime utcNow)
```

AST · строки 219–230

```
221 Объявляет — int idx = tool.Deployments.Count - 1;
222 Цикл — for (; idx >= 0; idx--)
224   Если phase <= tool.Deployments[idx].GetProgressValue(utcNow) || idx == 0
226     Возвращает tool.Deployments[idx]
229 Возвращает null
```

<a id="sym-14765"></a>

## GetProgressValue

Source/Programs/Shared/EpicGames.Horde/Tools/ITool.cs, строка 238 · method

```
GetProgressValue(this IToolDeployment deployment, DateTime utcNow)
```

AST · строки 238–252

```
240 Если deployment.StartedAt == null
242   Возвращает deployment.Progress
244 Иначе
244   Если deployment.Duration > TimeSpan.Zero
246     Возвращает Math.Clamp((utcNow - deployment.StartedAt.Value) / deployment.Duration, 0.0, 1.0)
249   Иначе
250     Возвращает 1.0
```

<a id="sym-14766"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Tools/IToolCollection.cs, строка 20 · method

```
GetAsync(ToolId id, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a tool with the given identifier
</summary>
<param name="id">The tool identifier</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>The requested tool, or null if it does not exist</returns>
```

<a id="sym-14767"></a>

## GetAllAsync

Source/Programs/Shared/EpicGames.Horde/Tools/IToolCollection.cs, строка 27 · method

```
GetAllAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets all the available tools
</summary>
<param name="cancellationToken"></param>
<returns>List of the available tools</returns>
```

<a id="sym-14768"></a>

## ToolDeploymentId

Source/Programs/Shared/EpicGames.Horde/Tools/ToolDeploymentId.cs, строка 18 · method

```
ToolDeploymentId(BinaryId Id)
```

Границы Ctags · строки 18–25

```
21 Вложенное определение — public static ToolDeploymentId Parse(string text) => new(BinaryId.Parse(text));
24 Вложенное определение — public override readonly string ToString() => Id.ToString();
```

<a id="sym-14769"></a>

## ToolId

Source/Programs/Shared/EpicGames.Horde/Tools/ToolId.cs, строка 20 · method

```
ToolId(StringId Id)
```

AST · строки 20–34

```
25 Инициализирует — : this(new StringId(id))
26 Пустое тело функции.
```

<a id="sym-14770"></a>

## GetToolResponse

Source/Programs/Shared/EpicGames.Horde/Tools/ToolMessages.cs, строка 26 · method

```
GetToolResponse(ToolId Id, string Name, string Description, string? Category, string? Group, List<string>? Platforms, List<GetToolDeploymentResponse> Deployments, bool Public, bool Bundled, bool ShowInUgs, bool ShowInDashboard, bool ShowInToolbox, Dictionary<string, string>? Metadata = null)
```

Комментарий исходника

```
<summary>
Describes a standalone, external tool hosted and deployed by Horde. Provides basic functionality for performing
gradual roll-out, versioning, etc...
</summary>
<param name="Id">Unique identifier for the tool</param>
<param name="Name">Name of the tool</param>
<param name="Description">Description for the tool</param>
<param name="Category">Category to display the tool in on the dashboard</param>
<param name="Group">Grouping key to control how different tools should be merged on the dashboard</param>
<param name="Platforms">List of platforms that this tool supports, as NET runtime identifiers.</param>
<param name="Deployments">Current deployments of this tool, sorted by time.</param>
<param name="Public">Whether this tool should be exposed for download on a public endpoint without authentication</param>
<param name="Bundled">Whether this tool is bundled with the server</param>
<param name="ShowInUgs">Whether to show this tool for download inside UGS</param>
<param name="ShowInDashboard">Whether to show this tool for download on the dashboard</param>
<param name="ShowInToolbox">Whether to show this tool for download in Unreal Toolbox</param>
<param name="Metadata">Metadata for the tool</param>
```

<a id="sym-14771"></a>

## GetToolSummaryResponse

Source/Programs/Shared/EpicGames.Horde/Tools/ToolMessages.cs, строка 46 · method

```
GetToolSummaryResponse(ToolId Id, string Name, string Description, string? Category, string? Group, List<string>? Platforms, string? Version, ToolDeploymentId? DeploymentId, ToolDeploymentState? DeploymentState, double? DeploymentProgress, bool Bundled, bool ShowInUgs, bool ShowInDashboard, bool ShowInToolbox, Dictionary<string, string>? Metadata = null)
```

Комментарий исходника

```
<summary>
Summary for a particular tool.
</summary>
<param name="Id">Unique identifier for the tool</param>
<param name="Name">Name of the tool</param>
<param name="Description">Description for the tool</param>
<param name="Category">Category to display the tool in on the dashboard</param>
<param name="Group">Grouping key to control how different tools should be merged on the dashboard</param>
<param name="Platforms">List of platforms that this tool supports, as NET runtime identifiers.</param>
<param name="Version">Version number of the current deployment of this tool</param>
<param name="DeploymentId">Identifier for the current deployment</param>
<param name="DeploymentState">Current state of the deployment</param>
<param name="DeploymentProgress">Current progress of the deployment</param>
<param name="Bundled">Whether this tool is bundled with the server</param>
<param name="ShowInUgs">Whether to show this tool for download inside UGS</param>
<param name="ShowInDashboard">Whether to show this tool for download on the dashboard</param>
<param name="ShowInToolbox">Whether to show this tool for download in the launcher</param>
<param name="Metadata">Metadata for the tool</param>
```

<a id="sym-14772"></a>

## GetToolsSummaryResponse

Source/Programs/Shared/EpicGames.Horde/Tools/ToolMessages.cs, строка 52 · method

```
GetToolsSummaryResponse(List<GetToolSummaryResponse> Tools)
```

Комментарий исходника

```
<summary>
Response when querying all tools
</summary>
<param name="Tools">List of tools currently available</param>
```

<a id="sym-14773"></a>

## GetToolDeploymentResponse

Source/Programs/Shared/EpicGames.Horde/Tools/ToolMessages.cs, строка 65 · method

```
GetToolDeploymentResponse(ToolDeploymentId Id, string Version, ToolDeploymentState State, double Progress, DateTime? StartedAt, TimeSpan Duration, RefName RefName, BlobLocator Locator)
```

Комментарий исходника

```
<summary>
Response object describing the deployment of a tool
</summary>
<param name="Id">Identifier for this deployment. A new identifier will be assigned to each created instance, so an identifier corresponds to a unique deployment.</param>
<param name="Version">Descriptive version string for this tool revision</param>
<param name="State">Current state of this deployment</param>
<param name="Progress">Current progress of the deployment</param>
<param name="StartedAt">Last time at which the progress started. Set to null if the deployment was paused.</param>
<param name="Duration">Length of time over which to make the deployment</param>
<param name="RefName">Reference to the deployment data</param>
<param name="Locator">Reference to this tool in Horde Storage</param>
```

<a id="sym-14774"></a>

## CreateToolDeploymentRequest

Source/Programs/Shared/EpicGames.Horde/Tools/ToolMessages.cs, строка 74 · method

```
CreateToolDeploymentRequest(string Version, double? Duration, bool? CreatePaused, HashedBlobRefValue Content)
```

Комментарий исходника

```
<summary>
Request for creating a new deployment
</summary>
<param name="Version">Nominal version string for this deployment</param>
<param name="Duration">Number of minutes over which to do the deployment</param>
<param name="CreatePaused">Whether to create the deployment in a paused state</param>
<param name="Content">Handle to a directory node with the content for the deployment</param>
```

<a id="sym-14775"></a>

## CreateToolDeploymentResponse

Source/Programs/Shared/EpicGames.Horde/Tools/ToolMessages.cs, строка 80 · method

```
CreateToolDeploymentResponse(ToolDeploymentId Id)
```

Комментарий исходника

```
<summary>
Response from creating a deployment
</summary>
<param name="Id">Identifier for the created deployment</param>
```

<a id="sym-14776"></a>

## GetUgsIssueBuildResponse

Source/Programs/Shared/EpicGames.Horde/Ugs/UgsMessages.cs, строка 335 · method

```
GetUgsIssueBuildResponse(string stream, int change, IssueBuildOutcome outcome)
```

Границы Ctags · строки 335–340

```
337 Записывает в Stream значение stream
338 Записывает в Change значение change
339 Записывает в Outcome значение (int)outcome
```

<a id="sym-14777"></a>

## GetUgsIssueDiagnosticResponse

Source/Programs/Shared/EpicGames.Horde/Ugs/UgsMessages.cs, строка 369 · method

```
GetUgsIssueDiagnosticResponse(long? buildId, string message, Uri url)
```

Границы Ctags · строки 369–374

```
371 Записывает в BuildId значение buildId
372 Записывает в Message значение message
373 Записывает в Url значение url
```

<a id="sym-14778"></a>

## UserId

Source/Programs/Shared/EpicGames.Horde/Users/UserId.cs, строка 16 · method

```
UserId(BinaryId Id)
```

Границы Ctags с фрагментами · строки 16–48

```
21 Объявляет — public static UserId Empty
21 Фрагмент с неоднозначным синтаксисом — { get; } = default;
26 Объявляет — public static UserId Anonymous
26 Вызывает { get; } = Parse("63f7d3525119b9aa4c0f035a")
29 Вложенное определение — public static UserId Parse(string text) => new(BinaryId.Parse(text));
32 Вложенное определение — public static bool TryParse(string text, out UserId id)
47 Вложенное определение — public override readonly string ToString() => Id.ToString();
```

<a id="sym-14779"></a>

## GetUserResponse

Source/Programs/Shared/EpicGames.Horde/Users/UserMessages.cs, строка 94 · method

```
GetUserResponse(UserId id, string name)
```

Границы Ctags · строки 94–98

```
96 Записывает в Id значение id
97 Записывает в Name значение name
```

<a id="sym-14780"></a>

## GetUserClaimResponse

Source/Programs/Shared/EpicGames.Horde/Users/UserMessages.cs, строка 119 · method

```
GetUserClaimResponse(string type, string value)
```

Границы Ctags · строки 119–123

```
121 Записывает в Type значение type
122 Записывает в Value значение value
```

<a id="sym-14781"></a>

## UserAclPermission

Source/Programs/Shared/EpicGames.Horde/Users/UserMessages.cs, строка 149 · method

```
UserAclPermission(string scope, string action, bool isAuthorized)
```

Границы Ctags · строки 149–154

```
151 Записывает в Scope значение scope
152 Записывает в Action значение action
153 Записывает в IsAuthorized значение isAuthorized
```

<a id="sym-14782"></a>

## GetUserAclPermissionsResponse

Source/Programs/Shared/EpicGames.Horde/Users/UserMessages.cs, строка 170 · method

```
GetUserAclPermissionsResponse(List<UserAclPermission> aclPermissions)
```

Границы Ctags · строки 170–173

```
172 Записывает в AclPermissions значение aclPermissions
```

<a id="sym-14783"></a>

## GetJobTemplateSettingsResponse

Source/Programs/Shared/EpicGames.Horde/Users/UserMessages.cs, строка 209 · method

```
GetJobTemplateSettingsResponse(string streamId, string templateId, string templateHash, List<string> arguments, DateTime updateTimeUtc)
```

Границы Ctags · строки 209–216

```
211 Записывает в StreamId значение streamId
212 Записывает в TemplateId значение templateId
213 Записывает в TemplateHash значение templateHash
214 Записывает в Arguments значение arguments
215 Записывает в UpdateTimeUtc значение new DateTimeOffset(updateTimeUtc)
```

<a id="sym-14784"></a>

## GetThinUserInfoResponse

Source/Programs/Shared/EpicGames.Horde/Users/UserMessages.cs, строка 313 · method

```
GetThinUserInfoResponse(UserId id, string name, string? email, string? login)
```

Границы Ctags · строки 313–319

```
315 Записывает в Id значение id
316 Записывает в Name значение name
317 Записывает в Email значение email
318 Записывает в Login значение login
```

<a id="sym-14785"></a>

## ConfigDocAttribute

Source/Programs/Shared/EpicGames.Horde/Utilities/ConfigDocAttribute.cs, строка 36 · method

```
ConfigDocAttribute(string title, string linkRail, string fileName)
```

Границы Ctags · строки 36–41

```
38 Записывает в Title значение title
39 Записывает в LinkRail значение linkRail
40 Записывает в FileName значение fileName
```

<a id="sym-14786"></a>

## JobPath

Source/Programs/Shared/EpicGames.Horde/Utilities/HordeRoutes.cs, строка 22 · method

```
JobPath(Uri hordeUrl, string jobId)
```

AST · строки 22–27

```
24 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(jobId)
26 Возвращает new Uri(hordeUrl, $"job/{jobId}")
```

<a id="sym-14787"></a>

## JobPathFromEnv

Source/Programs/Shared/EpicGames.Horde/Utilities/HordeRoutes.cs, строка 42 · method

```
JobPathFromEnv()
```

AST · строки 42–51

```
44 Объявляет — Uri? url = HordeEnvVars.HordeUrl;
45 Объявляет — string? jobId = HordeEnvVars.JobId;
47 Вызывает ArgumentNullException.ThrowIfNull(url)
48 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(jobId)
50 Возвращает JobPath(url, jobId)
```

<a id="sym-14788"></a>

## StepPath

Source/Programs/Shared/EpicGames.Horde/Utilities/HordeRoutes.cs, строка 61 · method

```
StepPath(Uri hordeUrl, string jobId, string stepId)
```

AST · строки 61–70

```
63 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(jobId)
64 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(stepId)
66 Объявляет — QueryStringBuilder query = new();
67 Вызывает query.Add("step", stepId)
69 Возвращает new Uri(hordeUrl, $"job/{jobId}?{query}")
```

<a id="sym-14789"></a>

## StepPathFromEnv

Source/Programs/Shared/EpicGames.Horde/Utilities/HordeRoutes.cs, строка 86 · method

```
StepPathFromEnv()
```

AST · строки 86–97

```
88 Объявляет — Uri? url = HordeEnvVars.HordeUrl;
89 Объявляет — string? jobId = HordeEnvVars.JobId;
90 Объявляет — string? stepId = HordeEnvVars.StepId;
92 Вызывает ArgumentNullException.ThrowIfNull(url)
93 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(jobId)
94 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(stepId)
96 Возвращает StepPath(url, jobId, stepId)
```

<a id="sym-14790"></a>

## TestAutomationPath

Source/Programs/Shared/EpicGames.Horde/Utilities/HordeRoutes.cs, строка 107 · method

```
TestAutomationPath(Uri hordeUrl, string jobId, string stepId)
```

AST · строки 107–117

```
109 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(jobId)
110 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(stepId)
112 Объявляет — QueryStringBuilder query = new();
113 Вызывает query.Add("job", jobId)
114 Вызывает query.Add("step", stepId)
116 Возвращает new Uri(hordeUrl, $"test-automation?{query}")
```

<a id="sym-14791"></a>

## TestAutomationPathFromEnv

Source/Programs/Shared/EpicGames.Horde/Utilities/HordeRoutes.cs, строка 134 · method

```
TestAutomationPathFromEnv()
```

AST · строки 134–145

```
136 Объявляет — Uri? url = HordeEnvVars.HordeUrl;
137 Объявляет — string? jobId = HordeEnvVars.JobId;
138 Объявляет — string? stepId = HordeEnvVars.StepId;
140 Вызывает ArgumentNullException.ThrowIfNull(url)
141 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(jobId)
142 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(stepId)
144 Возвращает TestAutomationPath(url, jobId, stepId)
```

<a id="sym-14792"></a>

## LogPath

Source/Programs/Shared/EpicGames.Horde/Utilities/HordeRoutes.cs, строка 155 · method

```
LogPath(Uri hordeUrl, string logId)
```

AST · строки 155–160

```
157 Вызывает ArgumentException.ThrowIfNullOrWhiteSpace(logId)
159 Возвращает new Uri(hordeUrl, $"log/{logId}")
```

<a id="sym-14793"></a>

## TimeSuffix

Source/Programs/Shared/EpicGames.Horde/Utilities/IntervalJsonConverter.cs, строка 15 · method

```
TimeSuffix(string Text, long Ticks)
```

Явное объявление · строки 15–15

```
15 Первичный конструктор типа TimeSuffix. При создании экземпляра передаются параметры (string Text, long Ticks). Вид объявления — record_declaration.
```

<a id="sym-14794"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Utilities/IntervalJsonConverter.cs, строка 27 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 27–30

```
29 Возвращает Parse(reader.GetString())
```

<a id="sym-14795"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/Utilities/IntervalJsonConverter.cs, строка 35 · method

```
Parse(string? time)
```

AST · строки 35–88

```
37 Если String.IsNullOrEmpty(time)
39   Выбрасывает исключение — throw new FormatException("TimeSpan may not be empty");
42 Если TimeSpan.TryParse(time, out TimeSpan result)
44   Возвращает result
47 Объявляет — long ticks = 0;
48 Объявляет — int suffixIdx = 0;
49 Цикл — for (ReadOnlySpan<char> span = time.AsSpan(); span.Length > 0;)
51   Объявляет — long value = 0;
54   Объявляет — int length = 0;
55   Цикл — for (; length < span.Length && span[length] >= '0' && span[length] <= '9'; length++)
57     Записывает в value значение (value * 10) + (span[length] - '0')
59   Если length == 0
61     Выбрасывает исключение — throw new FormatException($"Unable to parse '{time}' as a TimeSpan. Invalid value.");
63   Записывает в span значение span.Slice(length)
66   Записывает в length значение 0
67   Цикл с условием — while (length < span.Length && !(span[length] >= '0' && span[length] <= '9'))
69     Операция — length++
71   Если length != 0
73     Цикл с условием — while (suffixIdx < s_timeSuffixes.Length && !s_timeSuffixes[suffixIdx].Text.AsSpan().SequenceEqual(span[0..length]))
75       Операция — suffixIdx++
77     Если suffixIdx == s_timeSuffixes.Length
79       Выбрасывает исключение — throw new FormatException($"Unable to parse '{time}' as a TimeSpan. Invalid suffix.");
81     Записывает в span значение span.Slice(length)
84   Обновляет ticks операцией += с s_timeSuffixes[suffixIdx++].Ticks * value
87 Возвращает new TimeSpan(ticks)
```

<a id="sym-14796"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Utilities/IntervalJsonConverter.cs, строка 91 · method

```
Write(Utf8JsonWriter writer, TimeSpan value, JsonSerializerOptions options)
```

AST · строки 91–108

```
93 Объявляет — long ticks = value.Ticks;
95 Объявляет — StringBuilder builder = new();
96 Цикл — for (int suffixIdx = 0; suffixIdx < s_timeSuffixes.Length; suffixIdx++)
98   Если ticks >= s_timeSuffixes[suffixIdx].Ticks
100     Объявляет — long timeValue = ticks / s_timeSuffixes[suffixIdx].Ticks;
101     Вызывает builder.Append(timeValue)
102     Вызывает builder.Append(s_timeSuffixes[suffixIdx].Text)
103     Обновляет ticks операцией -= с timeValue * s_timeSuffixes[suffixIdx].Ticks
107 Вызывает writer.WriteStringValue(builder.ToString())
```

<a id="sym-14797"></a>

## Serialize

Source/Programs/Shared/EpicGames.Horde/Utilities/OpenTelemetry.cs, строка 84 · method

```
Serialize(OpenTelemetrySettings settings, bool asBase64 = false)
```

AST · строки 84–88

```
86 Объявляет — string data = JsonSerializer.Serialize(settings);
87 Возвращает asBase64 ? Convert.ToBase64String(Encoding.UTF8.GetBytes(data)) : data
```

<a id="sym-14798"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Horde/Utilities/OpenTelemetry.cs, строка 97 · method

```
Deserialize(string data, bool asBase64 = false)
```

AST · строки 97–107

```
99 Объявляет — byte[] temp = asBase64 ? Convert.FromBase64String(data) : Encoding.UTF8.GetBytes(data);
100 Объявляет — OpenTelemetrySettings? settings = JsonSerializer.Deserialize<OpenTelemetrySettings>(temp);
101 Если settings == null
103   Выбрасывает исключение — throw new JsonException($"Unable to deserialize {nameof(OpenTelemetrySettings)} from JSON");
106 Возвращает settings
```

<a id="sym-14799"></a>

## PlatformFileLock

Source/Programs/Shared/EpicGames.Horde/Utilities/PlatformFileLock.cs, строка 18 · method

```
PlatformFileLock()
```

AST файла · строки 18–19

```
19 Результат выражения — _locked = true
```

<a id="sym-14800"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Utilities/PlatformFileLock.cs, строка 25 · method

```
CreateAsync(CancellationToken cancellationToken)
```

AST · строки 25–33

```
27 Если s_semaphore != null
29   Операция — await s_semaphore.WaitAsync(cancellationToken)
30   Возвращает new PlatformFileLock()
32 Возвращает null
```

<a id="sym-14801"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Utilities/PlatformFileLock.cs, строка 36 · method

```
Dispose()
```

AST · строки 36–43

```
38 Если _locked
40   Вызывает s_semaphore?.Release()
41   Записывает в _locked значение true
```

<a id="sym-14802"></a>

## CreateSemaphore

Source/Programs/Shared/EpicGames.Horde/Utilities/PlatformFileLock.cs, строка 45 · method

```
CreateSemaphore()
```

AST · строки 45–55

```
47 Если OperatingSystem.IsMacOS()
49   Возвращает new SemaphoreSlim(32)
52 Иначе
53   Возвращает null
```

<a id="sym-14803"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Utilities/TimeOfDayJsonConverter.cs, строка 17 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 17–20

```
19 Возвращает Parse(reader.GetString())
```

<a id="sym-14804"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Utilities/TimeOfDayJsonConverter.cs, строка 23 · method

```
Write(Utf8JsonWriter writer, TimeSpan value, JsonSerializerOptions options)
```

AST · строки 23–26

```
25 Вызывает writer.WriteStringValue($"{value.Hours}:{value.Minutes}")
```

<a id="sym-14805"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/Utilities/TimeOfDayJsonConverter.cs, строка 31 · method

```
Parse(string? text)
```

AST · строки 31–85

```
33 Если String.IsNullOrEmpty(text)
35   Вызывает ThrowInvalidTimeException(text)
38 Объявляет — Match match = Regex.Match(text, @"(?<hours>[0-9]+)(?:[.:](?<minutes>[0-9]+))?\s*(?<morning>am|pm)?$", RegexOptions.IgnoreCase);
39 Если !match.Success
41   Вызывает ThrowInvalidTimeException(text)
44 Объявляет — int hours = Int32.Parse(match.Groups["hours"].Value);
47 Объявляет — int minutes = 0;
49 Объявляет — Group minutesGroup = match.Groups["minutes"];
50 Если minutesGroup.Success
52   Записывает в minutes значение Int32.Parse(minutesGroup.Value)
53   Если minutes >= 60
55     Вызывает ThrowInvalidTimeException(text)
60 Объявляет — Group morningGroup = match.Groups["morning"];
61 Если morningGroup.Success
63   Если hours == 12
65     Записывает в hours значение 0
67   Иначе
67     Если hours == 0 || hours > 12
69       Вызывает ThrowInvalidTimeException(text)
71   Если String.Equals(morningGroup.Value, "pm", StringComparison.OrdinalIgnoreCase)
73     Обновляет hours операцией += с 12
77 Иначе
78   Если hours >= 24
80     Вызывает ThrowInvalidTimeException(text)
84 Возвращает new TimeSpan(hours, minutes, 0)
```

<a id="sym-14806"></a>

## ThrowInvalidTimeException

Source/Programs/Shared/EpicGames.Horde/Utilities/TimeOfDayJsonConverter.cs, строка 88 · method

```
ThrowInvalidTimeException(string? text)
```

AST · строки 88–91

```
90 Выбрасывает исключение — throw new FormatException($"Unable to parse schedule time value '{text ?? "(null)"}'");
```

<a id="sym-14807"></a>

## ComputeSpan

Source/Programs/Shared/EpicGames.IoHash.Tests/Blake3HashTests.cs, строка 19 · method

```
ComputeSpan()
```

AST · строки 19–22

```
21 Вызывает Assert.AreEqual(Core.Blake3Hash.Compute(s_testData.Span), s_testHash)
```

<a id="sym-14808"></a>

## ComputeSequence

Source/Programs/Shared/EpicGames.IoHash.Tests/Blake3HashTests.cs, строка 25 · method

```
ComputeSequence()
```

AST · строки 25–28

```
27 Вызывает Assert.AreEqual(Core.Blake3Hash.Compute(new ReadOnlySequence<byte>(s_testData)), s_testHash)
```

<a id="sym-14809"></a>

## ComputeStream

Source/Programs/Shared/EpicGames.IoHash.Tests/Blake3HashTests.cs, строка 31 · method

```
ComputeStream()
```

AST · строки 31–37

```
33 Объявляет — using MemoryStream stream = new(s_testData.Length);
34 Вызывает stream.Write(s_testData.Span)
35 Записывает в stream.Position значение 0
36 Вызывает Assert.AreEqual(Core.Blake3Hash.Compute(stream), s_testHash)
```

<a id="sym-14810"></a>

## ComputeStreamAsync

Source/Programs/Shared/EpicGames.IoHash.Tests/Blake3HashTests.cs, строка 40 · method

```
ComputeStreamAsync()
```

AST · строки 40–46

```
42 Объявляет — using MemoryStream stream = new(s_testData.Length);
43 Вызывает stream.Write(s_testData.Span)
44 Записывает в stream.Position значение 0
45 Вызывает Assert.AreEqual(await Core.Blake3Hash.ComputeAsync(stream), s_testHash)
```

<a id="sym-14811"></a>

## Parse

Source/Programs/Shared/EpicGames.IoHash.Tests/Blake3HashTests.cs, строка 49 · method

```
Parse()
```

AST · строки 49–52

```
51 Вызывает Assert.AreEqual(Core.Blake3Hash.Parse(s_testHash.ToString()), s_testHash)
```

<a id="sym-14812"></a>

## ComputeSpan

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 20 · method

```
ComputeSpan()
```

AST · строки 20–23

```
22 Вызывает Assert.AreEqual(Core.IoHash.Compute(s_testData.Span), s_testHash)
```

<a id="sym-14813"></a>

## ComputeSequence

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 26 · method

```
ComputeSequence()
```

AST · строки 26–29

```
28 Вызывает Assert.AreEqual(Core.IoHash.Compute(new ReadOnlySequence<byte>(s_testData)), s_testHash)
```

<a id="sym-14814"></a>

## ComputeStream

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 32 · method

```
ComputeStream()
```

AST · строки 32–38

```
34 Объявляет — using MemoryStream stream = new(s_testData.Length);
35 Вызывает stream.Write(s_testData.Span)
36 Записывает в stream.Position значение 0
37 Вызывает Assert.AreEqual(Core.IoHash.Compute(stream), s_testHash)
```

<a id="sym-14815"></a>

## ComputeStreamAsync

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 41 · method

```
ComputeStreamAsync()
```

AST · строки 41–47

```
43 Объявляет — using MemoryStream stream = new(s_testData.Length);
44 Вызывает stream.Write(s_testData.Span)
45 Записывает в stream.Position значение 0
46 Вызывает Assert.AreEqual(await Core.IoHash.ComputeAsync(stream), s_testHash)
```

<a id="sym-14816"></a>

## FromBlake3Hash

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 50 · method

```
FromBlake3Hash()
```

AST · строки 50–53

```
52 Вызывает Assert.AreEqual(new Core.IoHash(Core.Blake3Hash.Compute(s_testData.Span).Span), s_testHash)
```

<a id="sym-14817"></a>

## Parse

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 56 · method

```
Parse()
```

AST · строки 56–60

```
58 Вызывает Assert.AreEqual(Core.IoHash.Parse(s_testHash.ToString()), s_testHash)
59 Вызывает Assert.AreEqual(Core.IoHash.Parse(Encoding.ASCII.GetBytes(s_testHash.ToString())), s_testHash)
```

<a id="sym-14818"></a>

## TryParse

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 63 · method

```
TryParse()
```

AST · строки 63–74

```
65 Объявляет — Core.IoHash result;
66 Вызывает Assert.IsTrue(Core.IoHash.TryParse(s_testHash.ToString(), out result))
67 Вызывает Assert.AreEqual(result, s_testHash)
69 Вызывает Assert.IsTrue(Core.IoHash.TryParse(Encoding.ASCII.GetBytes(s_testHash.ToString()), out result))
70 Вызывает Assert.AreEqual(result, s_testHash)
72 Вызывает Assert.IsFalse(Core.IoHash.TryParse(String.Empty, out _))
73 Вызывает Assert.IsFalse(Core.IoHash.TryParse(Encoding.ASCII.GetBytes(String.Empty), out _))
```

<a id="sym-14819"></a>

## JsonConverterMultiSegment

Source/Programs/Shared/EpicGames.IoHash.Tests/IoHashTests.cs, строка 80 · method

```
JsonConverterMultiSegment(int splitPoint)
```

AST · строки 80–90

```
82 Объявляет — string json = $"\"{s_testHash}\"";
83 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(json);
84 Объявляет — ReadOnlySequence<byte> sequence = Core.ReadOnlySequence.Create<byte>([bytes.AsMemory(0, splitPoint), bytes.AsMemory(splitPoint)]);
86 Объявляет — Utf8JsonReader reader = new(sequence);
87 Вызывает reader.Read()
88 Объявляет — Core.IoHash result = JsonSerializer.Deserialize<Core.IoHash>(ref reader);
89 Вызывает Assert.AreEqual(s_testHash, result)
```

<a id="sym-14820"></a>

## Blake3Hash

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 46 · method

```
Blake3Hash(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 46–54

```
48 Если memory.Length != NumBytes
50   Выбрасывает исключение — throw new ArgumentException($"Blake3Hash must be {NumBytes} bytes long");
53 Записывает в Memory значение memory
```

<a id="sym-14821"></a>

## Compute

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 61 · method

```
Compute(ReadOnlySpan<byte> data)
```

AST · строки 61–66

```
63 Объявляет — byte[] output = new byte[32];
64 Вызывает Blake3.Hasher.Hash(data, output)
65 Возвращает new Blake3Hash(output)
```

<a id="sym-14822"></a>

## Compute

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 73 · method

```
Compute(ReadOnlySequence<byte> sequence)
```

AST · строки 73–91

```
75 Если sequence.IsSingleSegment
77   Возвращает Compute(sequence.FirstSpan)
80 Область использования — using (Blake3.Hasher hasher = Blake3.Hasher.New())
82   Перебор — foreach (ReadOnlyMemory<byte> segment in sequence)
84     Вызывает hasher.Update(segment.Span)
87   Объявляет — byte[] output = new byte[32];
88   Вызывает hasher.Finalize(output)
89   Возвращает new Blake3Hash(output)
```

<a id="sym-14823"></a>

## Compute

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 98 · method

```
Compute(Stream stream)
```

AST · строки 98–113

```
100 Область использования — using (Blake3.Hasher hasher = Blake3.Hasher.New())
102   Объявляет — Span<byte> buffer = new byte[16384];
103   Объявляет — int length;
104   Цикл с условием — while ((length = stream.Read(buffer)) > 0)
106     Вызывает hasher.Update(buffer.Slice(0, length))
109   Объявляет — byte[] output = new byte[32];
110   Вызывает hasher.Finalize(output)
111   Возвращает new Blake3Hash(output)
```

<a id="sym-14824"></a>

## ComputeAsync

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 121 · method

```
ComputeAsync(Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 121–136

```
123 Область использования — using (Blake3.Hasher hasher = Blake3.Hasher.New())
125   Объявляет — Memory<byte> buffer = new byte[16384];
126   Объявляет — int length;
127   Цикл с условием — while ((length = await stream.ReadAsync(buffer, cancellationToken)) > 0)
129     Вызывает hasher.Update(buffer.Slice(0, length).Span)
132   Объявляет — byte[] output = new byte[32];
133   Вызывает hasher.Finalize(output)
134   Возвращает new Blake3Hash(output)
```

<a id="sym-14825"></a>

## Parse

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 143 · method

```
Parse(string text)
```

AST · строки 143–146

```
145 Возвращает new Blake3Hash(StringUtils.ParseHexString(text))
```

<a id="sym-14826"></a>

## CompareTo

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 149 · method

```
CompareTo(Blake3Hash other)
```

AST · строки 149–163

```
151 Объявляет — ReadOnlySpan<byte> a = Span;
152 Объявляет — ReadOnlySpan<byte> b = other.Span;
154 Цикл — for (int idx = 0; idx < a.Length && idx < b.Length; idx++)
156   Объявляет — int compare = a[idx] - b[idx];
157   Если compare != 0
159     Возвращает compare
162 Возвращает a.Length - b.Length
```

<a id="sym-14827"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 172 · method

```
GetHashCode()
```

AST · строки 172–172

```
172 Результат выражения — BinaryPrimitives.ReadInt32LittleEndian(Span)
```

<a id="sym-14828"></a>

## ToString

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 175 · method

```
ToString()
```

AST · строки 175–175

```
175 Результат выражения — StringUtils.FormatHexString(Memory.Span)
```

<a id="sym-14829"></a>

## operator ==

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 180 · method

```
operator ==(Blake3Hash a, Blake3Hash b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
```

<a id="sym-14830"></a>

## operator !=

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 185 · method

```
operator !=(Blake3Hash a, Blake3Hash b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
```

<a id="sym-14831"></a>

## operator >

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 190 · method

```
operator >(Blake3Hash a, Blake3Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A > B
</summary>
```

<a id="sym-14832"></a>

## operator <

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 195 · method

```
operator <(Blake3Hash a, Blake3Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A is less than B
</summary>
```

<a id="sym-14833"></a>

## operator <=

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 205 · method

```
operator <=(Blake3Hash a, Blake3Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A is less than or equal to B
</summary>
```

<a id="sym-14834"></a>

## ReadBlake3Hash

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 218 · method

```
ReadBlake3Hash(this MemoryReader reader)
```

AST · строки 218–221

```
220 Возвращает new Blake3Hash(reader.ReadFixedLengthBytes(Blake3Hash.NumBytes))
```

<a id="sym-14835"></a>

## WriteBlake3Hash

Source/Programs/Shared/EpicGames.IoHash/Blake3Hash.cs, строка 228 · method

```
WriteBlake3Hash(this MemoryWriter writer, Blake3Hash hash)
```

AST · строки 228–231

```
230 Вызывает writer.WriteFixedLengthBytes(hash.Span)
```

<a id="sym-14836"></a>

## IoHash

Source/Programs/Shared/EpicGames.IoHash/IoHash.cs, строка 23 · method

```
IoHash(ulong a, ulong b, uint c)
```

AST · строки 23–420

```
59 Инициализирует — : this(BinaryPrimitives.ReadUInt64BigEndian(span), BinaryPrimitives.ReadUInt64BigEndian(span.Slice(8)), BinaryPrimitives.ReadUInt32BigEndian(span.Slice(16)))
60 Пустое тело функции.
```

<a id="sym-14837"></a>

## ReadIoHash

Source/Programs/Shared/EpicGames.IoHash/IoHash.cs, строка 432 · method

```
ReadIoHash(this BinaryArchiveReader reader)
```

AST · строки 432–436

```
434 Объявляет — byte[]? data = reader.ReadByteArray();
435 Возвращает data == null ? null : new(data)
```

<a id="sym-14838"></a>

## ReadIoHash

Source/Programs/Shared/EpicGames.IoHash/IoHash.cs, строка 443 · method

```
ReadIoHash(this IMemoryReader reader)
```

AST · строки 443–443

```
443 Результат выражения — new(reader.ReadFixedLengthBytes(IoHash.NumBytes).Span)
```

<a id="sym-14839"></a>

## WriteIoHash

Source/Programs/Shared/EpicGames.IoHash/IoHash.cs, строка 450 · method

```
WriteIoHash(this BinaryArchiveWriter writer, IoHash? hash)
```

AST · строки 450–450

```
450 Результат выражения — writer.WriteByteArray(hash?.ToByteArray())
```

<a id="sym-14840"></a>

## WriteIoHash

Source/Programs/Shared/EpicGames.IoHash/IoHash.cs, строка 457 · method

```
WriteIoHash(this IMemoryWriter writer, IoHash hash)
```

AST · строки 457–461

```
459 Вызывает hash.CopyTo(writer.GetSpan(IoHash.NumBytes))
460 Вызывает writer.Advance(IoHash.NumBytes)
```

<a id="sym-14841"></a>

## Read

Source/Programs/Shared/EpicGames.IoHash/IoHash.cs, строка 470 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 470–470

```
470 Результат выражения — IoHash.Parse(reader.GetUtf8String())
```

<a id="sym-14842"></a>

## Write

Source/Programs/Shared/EpicGames.IoHash/IoHash.cs, строка 473 · method

```
Write(Utf8JsonWriter writer, IoHash value, JsonSerializerOptions options)
```

AST · строки 473–473

```
473 Результат выражения — writer.WriteStringValue(value.ToUtf8String().Span)
```

<a id="sym-14843"></a>

## MakeAbsolutePath

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 22 · method

```
MakeAbsolutePath(string path)
```

AST · строки 22–22

```
22 Результат выражения — FileReference.Combine(s_rootDir, path).FullName
```

<a id="sym-14844"></a>

## Log

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 34 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 34–45

```
36 Объявляет — LogEvent logEvent = LogEvent.Read(JsonLogEvent.FromLoggerState(logLevel, eventId, state, exception, formatter).Data.Span);
37 Если logEvent.Level != LogLevel.Information || logEvent.Id != default || logEvent.Properties != null
39   Объявляет — KeyValuePair<string, object?>[] items = [new KeyValuePair<string, object?>(LogLine, _logLineIndex)];
40   Записывает в logEvent.Properties значение (logEvent.Properties == null) ? items : Enumerable.Concat(logEvent.Properties, items)
41   Вызывает _events.Add(logEvent)
44 Операция — _logLineIndex++
```

<a id="sym-14845"></a>

## StructuredOutputMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 49 · method

```
StructuredOutputMatcher()
```

AST · строки 49–78

```
51 Объявляет — string[] lines = [ new LogEvent(DateTime.UtcNow, LogLevel.Information, new EventId(123), "Hello 123", null, null, null).ToJson(), new LogEvent(DateTime.UtcNow, LogLevel.Information, default, "Building 43 projects (see Log \u0027Engine/Programs/AutomationTool/Saved/Logs/Log.txt\u0027 for more details)", null, null, null).ToJson(), new LogEvent(DateTime.UtcNow, LogLevel.Warning, default, " Restore...", null, null, null).ToJson(), new LogEvent(DateTime.UtcNow, LogLevel.Error, default, " Build...", null, null, null).ToJson(), ];
59 Объявляет — List<LogEvent> logEvents = Parse(lines);
60 Вызывает Assert.AreEqual(3, logEvents.Count)
62 Объявляет — int idx = 0;
64 Объявляет — LogEvent logEvent = logEvents[idx++];
65 Вызывает Assert.AreEqual(LogLevel.Information, logEvent.Level)
66 Вызывает Assert.AreEqual(new EventId(123), logEvent.Id)
67 Вызывает Assert.AreEqual("Hello 123", logEvent.Message)
69 Записывает в logEvent значение logEvents[idx++]
70 Вызывает Assert.AreEqual(LogLevel.Warning, logEvent.Level)
71 Вызывает Assert.AreEqual(new EventId(0), logEvent.Id)
72 Вызывает Assert.AreEqual(" Restore...", logEvent.Message)
74 Записывает в logEvent значение logEvents[idx++]
75 Вызывает Assert.AreEqual(LogLevel.Error, logEvent.Level)
76 Вызывает Assert.AreEqual(new EventId(0), logEvent.Id)
77 Вызывает Assert.AreEqual(" Build...", logEvent.Message)
```

<a id="sym-14846"></a>

## ExitCodeEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 81 · method

```
ExitCodeEventMatcher()
```

AST · строки 81–95

```
83 Объявляет — string[] lines = [ @"Took 620.820352s to run UE4Editor-Cmd.exe, ExitCode=777003", @"Editor terminated with exit code 777003 while running GenerateSkinSwapDetections for D:\Build\++UE5\Sync\ShooterGame\ShooterGame.uproject; see log D:\Build\++UE5\Sync\Engine\Programs\AutomationTool\Saved\Logs\GenerateSkinSwapDetections-2020.08.18-21.47.07.txt", @"Error executing D:\build\++ShooterGame\Sync\Engine\Build\Windows\link - filter\link - filter.exe(tool returned code: STATUS_ACCESS_VIOLATION)", @"Error executing C:\Windows\system32\cmd.exe (tool returned code: 1)", @"AutomationTool exiting with ExitCode=1 (Error_Unknown)", @"BUILD FAILED" ];
93 Объявляет — List<LogEvent> logEvents = Parse(lines);
94 Вызывает CheckEventGroup(logEvents, 1, 3, LogLevel.Error, KnownLogEvents.ExitCode)
```

<a id="sym-14847"></a>

## ExitCodeEventMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 98 · method

```
ExitCodeEventMatcher2()
```

AST · строки 98–109

```
100 Объявляет — string[] lines = [ @"1 error generated.", @"", @"Error executing d:\build\AutoSDK\Sync\HostWin64\Android\-24\ndk\21.4.7075529\toolchains\llvm\prebuilt\windows-x86_64\bin\clang++.exe (tool returned code: 1)", ];
107 Объявляет — List<LogEvent> logEvents = Parse(lines);
108 Вызывает CheckEventGroup(logEvents, 2, 1, LogLevel.Error, KnownLogEvents.ExitCode)
```

<a id="sym-14848"></a>

## ExitCodeEventMatcher3

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 112 · method

```
ExitCodeEventMatcher3()
```

AST · строки 112–125

```
114 Объявляет — string[] lines = [ @"Took 5406.5523184s to run UnrealEditor-Cmd.exe, ExitCode=-1073741819", @"Editor terminated with exit code -1073741819 while running Cook for D:\build\++UE5\Sync\Samples\Games\AncientGame\AncientGame.uproject; see log d:\build\++UE5\Sync\Engine\Programs\AutomationTool\Saved\Logs\Cook-2022.11.11-08.02.19.txt", @"AutomationTool executed for 1h 33m 5s", @"AutomationTool exiting with ExitCode=1 (Error_Unknown)", @"BUILD FAILED" ];
123 Объявляет — List<LogEvent> logEvents = Parse(lines);
124 Вызывает CheckEventGroup(logEvents, 1, 1, LogLevel.Error, KnownLogEvents.ExitCode)
```

<a id="sym-14849"></a>

## ExitCodeEventMatcher4

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 128 · method

```
ExitCodeEventMatcher4()
```

AST · строки 128–139

```
130 Объявляет — string[] lines = [ @"/app/Source/Programs/Horde/Plugins/Build/HordeServer.Build.Tests/Agents/AgentServiceTest.cs(221,126): error CS1503: Argument 4: cannot convert from 'EpicGames.Horde.Agents.AgentStatus?' to 'EpicGames.Horde.Agents.AgentStatus' [/app/Source/Programs/Horde/Plugins/Build/HordeServer.Build.Tests/HordeServer.Build.Tests.csproj]", @"ERROR: process ""/bin/sh -c bash Source/Programs/Horde/Scripts/test.sh"" did not complete successfully: exit code: 1" ];
136 Объявляет — List<LogEvent> logEvents = Parse(lines);
137 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Error, KnownLogEvents.Compiler)
138 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 1, 1, LogLevel.Error, KnownLogEvents.ExitCode)
```

<a id="sym-14850"></a>

## CrashEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 142 · method

```
CrashEventMatcher()
```

AST · строки 142–171

```
144 Объявляет — string[] lines = [ @"   LogOutputDevice: Error: begin: stack for UAT", @"   LogOutputDevice: Error: === Handled ensure: ===", @"   LogOutputDevice: Error:", @"   LogOutputDevice: Error: Ensure condition failed: Foo [File:D:/build/++UE5/Sync/Foo.cpp] [Line: 233]", @"   LogOutputDevice: Error:", @"   LogOutputDevice: Error: Stack:", @"   LogOutputDevice: Error: [Callstack] 0x00007ff6b68a035d UnrealEditor-Cmd.exe!GuardedMain() [D:\build\++UE5\Sync\Engine\Source\Runtime\Launch\Private\Launch.cpp:129]", @"   LogOutputDevice: Error: [Callstack] 0x00007ff6b68a05fa UnrealEditor-Cmd.exe!GuardedMainWrapper() [D:\build\++UE5\Sync\Engine\Source\Runtime\Launch\Private\Windows\LaunchWindows.cpp:142]", @"   LogOutputDevice: Error: [Callstack] 0x00007ff6b68b522d UnrealEditor-Cmd.exe!WinMain() [D:\build\++UE5\Sync\Engine\Source\Runtime\Launch\Private\Windows\LaunchWindows.cpp:273]", @"   LogOutputDevice: Error: [Callstack] 0x00007ff6b68b7522 UnrealEditor-Cmd.exe!__scrt_common_main_seh() [D:\a01\_work\9\s\src\vctools\crt\vcstartup\src\startup\exe_common.inl:288]", @"   LogOutputDevice: Error: [Callstack] 0x00007ff96a517974 KERNEL32.DLL!UnknownFunction []", @"   LogOutputDevice: Error: [Callstack] 0x00007ff96d14a271 ntdll.dll!UnknownFunction []", @"   LogOutputDevice: Error:", @"   LogOutputDevice: Error: end: stack for UAT" ];
163 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
164 Вызывает CheckEventGroup(logEvents, 0, 14, LogLevel.Error, KnownLogEvents.Engine_Crash)
168 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines).Replace("Error:", "Warning:", StringComparison.Ordinal));
169 Вызывает CheckEventGroup(logEvents, 0, 14, LogLevel.Warning, KnownLogEvents.Engine_Crash)
```

<a id="sym-14851"></a>

## CrashEventMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 174 · method

```
CrashEventMatcher2()
```

AST · строки 174–184

```
176 Объявляет — string[] lines = [ @"Took 620.820352s to run UE4Editor-Cmd.exe, ExitCode=3", @"Took 620.820352s to run UE4Editor-Cmd.exe, ExitCode=30", ];
182 Объявляет — List<LogEvent> logEvents = Parse(lines);
183 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.AutomationTool_CrashExitCode)
```

<a id="sym-14852"></a>

## AssertionFailedEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 187 · method

```
AssertionFailedEventMatcher()
```

AST · строки 187–196

```
189 Объявляет — string[] lines = [ @"Assertion failed: !NumUsed.GetValue() [File:Runtime/Core/Public/Containers/LockFreeFixedSizeAllocator.h] [Line: 201]" ];
194 Объявляет — List<LogEvent> logEvents = Parse(lines);
195 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Engine_AssertionFailed)
```

<a id="sym-14853"></a>

## SymbolStripSpuriousEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 199 · method

```
SymbolStripSpuriousEventMatcher()
```

AST · строки 199–214

```
203 Объявляет — string[] lines = [ @"Stripping symbols: d:\build\++UE5\Sync\Engine\Plugins\Runtime\GoogleVR\GoogleVRController\Binaries\Win64\UnrealEditor-GoogleVRController.pdb -> d:\build\++UE5\Sync\ArchiveForUGS\Staging\Engine\Plugins\Runtime\GoogleVR\GoogleVRController\Binaries\Win64\UnrealEditor-GoogleVRController.pdb", @"ERROR: Error: EC_OK -- ??", @"ERROR:", @"Stripping symbols: d:\build\++UE5\Sync\Engine\Plugins\Runtime\GoogleVR\GoogleVRHMD\Binaries\Win64\UnrealEditor-GoogleVRHMD.pdb -> d:\build\++UE5\Sync\ArchiveForUGS\Staging\Engine\Plugins\Runtime\GoogleVR\GoogleVRHMD\Binaries\Win64\UnrealEditor-GoogleVRHMD.pdb", ];
211 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
212 Вызывает CheckEventGroup(logEvents, 1, 2, LogLevel.Information, KnownLogEvents.Systemic_PdbUtil)
```

<a id="sym-14854"></a>

## CsCompileEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 217 · method

```
CsCompileEventMatcher()
```

AST · строки 217–250

```
221 Объявляет — string[] lines = [ @"  GenerateSigningRequestDialog.cs(22,7): error CS0246: The type or namespace name 'Org' could not be found (are you missing a using directive or an assembly reference?) [" + MakeAbsolutePath(@"Engine\Source\Programs\IOS\iPhonePackager\iPhonePackager.csproj") + @"]", @"  Utilities.cs(16,7): error CS0246: The type or namespace name 'Org' could not be found (are you missing a using directive or an assembly reference?) [" + MakeAbsolutePath(@"Engine\Source\Programs\IOS\iPhonePackager\iPhonePackager.csproj") + @"]" ];
227 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
228 Вызывает Assert.AreEqual(2, logEvents.Count)
230 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Error, KnownLogEvents.Compiler)
231 Вызывает Assert.AreEqual("CS0246", logEvents[0].GetProperty("code").ToString())
232 Вызывает Assert.AreEqual("22", logEvents[0].GetProperty("line").ToString())
234 Объявляет — LogValue fileProperty1 = (LogValue)logEvents[0].GetProperty("file");
235 Вызывает Assert.AreEqual(@"GenerateSigningRequestDialog.cs", fileProperty1.Text)
236 Вызывает Assert.AreEqual(@"SourceFile", fileProperty1.Type.ToString())
237 Вызывает Assert.AreEqual(@"Engine/Source/Programs/IOS/iPhonePackager/GenerateSigningRequestDialog.cs", fileProperty1.Properties![LogEventPropertyName.RelativePath]?.ToString())
238 Вызывает Assert.AreEqual(@"//UE4/Main/Engine/Source/Programs/IOS/iPhonePackager/GenerateSigningRequestDialog.cs@12345", fileProperty1.Properties[LogEventPropertyName.DepotPath]?.ToString())
240 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 1, 1, LogLevel.Error, KnownLogEvents.Compiler)
241 Вызывает Assert.AreEqual("CS0246", logEvents[1].GetProperty("code").ToString())
242 Вызывает Assert.AreEqual("16", logEvents[1].GetProperty("line").ToString())
244 Объявляет — LogValue fileProperty2 = (LogValue)logEvents[1].GetProperty("file");
245 Вызывает Assert.AreEqual(@"Utilities.cs", fileProperty2.Text)
246 Вызывает Assert.AreEqual(@"SourceFile", fileProperty2.Type.ToString())
247 Вызывает Assert.AreEqual(@"Engine/Source/Programs/IOS/iPhonePackager/Utilities.cs", fileProperty2.Properties![LogEventPropertyName.RelativePath]?.ToString())
248 Вызывает Assert.AreEqual(@"//UE4/Main/Engine/Source/Programs/IOS/iPhonePackager/Utilities.cs@12345", fileProperty2.Properties[LogEventPropertyName.DepotPath]?.ToString())
```

<a id="sym-14855"></a>

## CsCompileEventMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 253 · method

```
CsCompileEventMatcher2()
```

AST · строки 253–274

```
257 Объявляет — string[] lines = [ @"  Configuration\TargetRules.cs(1497,58): warning CS8625: Cannot convert null literal to non-nullable reference type. [" + MakeAbsolutePath(@"Engine\Source\Programs\UnrealBuildTool\UnrealBuildTool.csproj") + @"]", ];
262 Объявляет — List<LogEvent> events = Parse(String.Join("\n", lines));
263 Вызывает CheckEventGroup(events, 0, 1, LogLevel.Warning, KnownLogEvents.Compiler)
265 Вызывает Assert.AreEqual("CS8625", events[0].GetProperty("code").ToString())
266 Вызывает Assert.AreEqual("1497", events[0].GetProperty("line").ToString())
268 Объявляет — LogValue fileProperty = (LogValue)events[0].GetProperty("file");
269 Вызывает Assert.AreEqual(@"Configuration\TargetRules.cs", fileProperty.Text)
270 Вызывает Assert.AreEqual(@"SourceFile", fileProperty.Type.ToString())
271 Вызывает Assert.AreEqual(@"Engine/Source/Programs/UnrealBuildTool/Configuration/TargetRules.cs", fileProperty.Properties![LogEventPropertyName.RelativePath]?.ToString())
272 Вызывает Assert.AreEqual(@"//UE4/Main/Engine/Source/Programs/UnrealBuildTool/Configuration/TargetRules.cs@12345", fileProperty.Properties![LogEventPropertyName.DepotPath]?.ToString())
```

<a id="sym-14856"></a>

## CsCompileEventMatcher3

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 277 · method

```
CsCompileEventMatcher3()
```

AST · строки 277–312

```
281 Объявляет — string absPath = MakeAbsolutePath(@"Engine\Source\Runtime\CoreOnline\CoreOnline.Build.cs");
283 Объявляет — string[] lines = [ @"  ERROR: " + absPath + @"(4,7): error CS0246: The type or namespace name 'Tools' could not be found (are you missing a using directive or an assembly reference?)", @"  WARNING: " + absPath + @"(4,7): warning CS0246: The type or namespace name 'Tools' could not be found (are you missing a using directive or an assembly reference?)" ];
289 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
290 Вызывает Assert.AreEqual(2, logEvents.Count)
292 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Error, KnownLogEvents.Compiler)
293 Вызывает Assert.AreEqual("CS0246", logEvents[0].GetProperty("code").ToString())
294 Вызывает Assert.AreEqual("4", logEvents[0].GetProperty("line").ToString())
296 Объявляет — LogValue fileProperty = (LogValue)logEvents[0].GetProperty("file");
297 Вызывает Assert.AreEqual(absPath, fileProperty.Text)
298 Вызывает Assert.AreEqual(@"SourceFile", fileProperty.Type.ToString())
299 Вызывает Assert.AreEqual(@"Engine/Source/Runtime/CoreOnline/CoreOnline.Build.cs", fileProperty.Properties![LogEventPropertyName.RelativePath]?.ToString())
300 Вызывает Assert.AreEqual(@"//UE4/Main/Engine/Source/Runtime/CoreOnline/CoreOnline.Build.cs@12345", fileProperty.Properties![LogEventPropertyName.DepotPath]?.ToString())
302 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 1, 1, LogLevel.Warning, KnownLogEvents.Compiler)
303 Вызывает Assert.AreEqual("CS0246", logEvents[1].GetProperty("code").ToString())
304 Вызывает Assert.AreEqual("4", logEvents[1].GetProperty("line").ToString())
306 Объявляет — LogValue fileProperty1 = logEvents[1].GetProperty<LogValue>("file");
307 Вызывает Assert.AreEqual(absPath, fileProperty1.Text)
308 Вызывает Assert.AreEqual(@"SourceFile", fileProperty1.Type.ToString())
309 Вызывает Assert.AreEqual(@"Engine/Source/Runtime/CoreOnline/CoreOnline.Build.cs", fileProperty1.Properties![LogEventPropertyName.RelativePath]?.ToString())
310 Вызывает Assert.AreEqual(@"//UE4/Main/Engine/Source/Runtime/CoreOnline/CoreOnline.Build.cs@12345", fileProperty1.Properties![LogEventPropertyName.DepotPath]?.ToString())
```

<a id="sym-14857"></a>

## CsCompileEventMatcher4

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 315 · method

```
CsCompileEventMatcher4()
```

AST · строки 315–347

```
319 Объявляет — string[] lines = [ @"Building AutomationTool...", @"Microsoft (R) Build Engine version 17.2.0+41abc5629 for .NET", @"Copyright (C) Microsoft Corporation. All rights reserved.", @"Engine/Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs(405,11): error CS1501: No overload for method 'ReadList' takes 2 arguments [Engine/Source/Programs/Shared/EpicGames.Horde/EpicGames.Horde.csproj]", @"Engine/Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs(423,12): error CS1501: No overload for method 'ReadList' takes 2 arguments [Engine/Source/Programs/Shared/EpicGames.Horde/EpicGames.Horde.csproj]", @"Build FAILED.", @"Engine/Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs(405,11): error CS1501: No overload for method 'ReadList' takes 2 arguments [Engine/Source/Programs/Shared/EpicGames.Horde/EpicGames.Horde.csproj]", @"Engine/Source/Programs/Shared/EpicGames.Horde/Storage/Workspace.cs(423,12): error CS1501: No overload for method 'ReadList' takes 2 arguments [Engine/Source/Programs/Shared/EpicGames.Horde/EpicGames.Horde.csproj]", @"    0 Warning(s)", @"    2 Error(s)", @"Time Elapsed 00:00:06.84", @"RunUBT ERROR: UnrealBuildTool failed to compile.", @"RunUAT.bat ERROR: AutomationTool failed to compile.", @"BUILD FAILED", ];
337 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
338 Вызывает Assert.AreEqual(6, logEvents.Count)
340 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 3, 1, LogLevel.Error, KnownLogEvents.Compiler)
341 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 4, 1, LogLevel.Error, KnownLogEvents.Compiler)
342 Вызывает CheckEventGroup(logEvents.Slice(2, 1), 6, 1, LogLevel.Error, KnownLogEvents.Compiler)
343 Вызывает CheckEventGroup(logEvents.Slice(3, 1), 7, 1, LogLevel.Error, KnownLogEvents.Compiler)
344 Вызывает CheckEventGroup(logEvents.Slice(4, 1), 11, 1, LogLevel.Error, KnownLogEvents.Compiler_Summary)
345 Вызывает CheckEventGroup(logEvents.Slice(5, 1), 12, 1, LogLevel.Error, KnownLogEvents.Compiler_Summary)
```

<a id="sym-14858"></a>

## CsCompileEventMatcher5

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 350 · method

```
CsCompileEventMatcher5()
```

AST · строки 350–367

```
352 Объявляет — string[] lines = [ @"  EpicGames.BuildGraph.Tests -> /mnt/horde/DMH/Sync/Engine/Source/Programs/Shared/EpicGames.BuildGraph.Tests/bin/Analyze/net6.0/EpicGames.BuildGraph.Tests.dll", @"Engine/Source/Programs/Shared/EpicGames.Horde/Storage/BlobData.cs(4,1): warning IDE0005: Using directive is unnecessary. [/mnt/horde/DMH/Sync/Engine/Source/Programs/Shared/EpicGames.Horde/EpicGames.Horde.csproj]", @"Engine/Source/Programs/Shared/EpicGames.Horde/Storage/BlobData.cs(7,1): warning IDE0005: Using directive is unnecessary. [/mnt/horde/DMH/Sync/Engine/Source/Programs/Shared/EpicGames.Horde/EpicGames.Horde.csproj]", @"  EpicGames.Horde -> /mnt/horde/DMH/Sync/Engine/Source/Programs/Shared/EpicGames.Horde/bin/Analyze/net6.0/EpicGames.Horde.dll", @"  RemoteWorker -> /mnt/horde/DMH/Sync/Engine/Source/Programs/Horde/Samples/RemoteWorker/bin/Debug/net6.0/RemoteWorker.dll", @"  EpicGames.Serialization.Tests -> /mnt/horde/DMH/Sync/Engine/Source/Programs/Shared/EpicGames.Serialization.Tests/bin/Analyze/net6.0/EpicGames.Serialization.Tests.dll", ];
362 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
363 Вызывает Assert.AreEqual(2, logEvents.Count)
365 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 1, 1, LogLevel.Warning, KnownLogEvents.Compiler)
366 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 2, 1, LogLevel.Warning, KnownLogEvents.Compiler)
```

<a id="sym-14859"></a>

## HttpEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 370 · method

```
HttpEventMatcher()
```

AST · строки 370–379

```
372 Объявляет — string[] lines = [ @"WARNING: Failed to resolve binaries for artifact fe1b277b-7751-4a52-8059-ec3f943811de:xsx with error: fe1b277b-7751-4a52-8059-ec3f943811de:xsx Failed.Unexpected error retrieving response.BaseUrl = https://content-service-latest-gamedev.cdae.dev.use1a.on.epicgames.com/api. Status = Timeout. McpConfig = ValkyrieDevLatest." ];
377 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
378 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Warning, KnownLogEvents.Generic)
```

<a id="sym-14860"></a>

## MicrosoftEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 382 · method

```
MicrosoftEventMatcher()
```

AST · строки 382–420

```
386 Объявляет — string[] lines = [ @" " + MakeAbsolutePath(@"Foo\Bar.txt") + @"(20): warning TL2012: Some error message", @" " + MakeAbsolutePath(@"Foo\Bar.txt") + @"(20, 30) : warning TL2034: Some error message", @" CSC : error CS2012: Cannot open 'D:\Build\++UE4\Sync\Engine\Source\Programs\Enterprise\Datasmith\DatasmithRevitExporter\Resources\obj\Release\DatasmithRevitResources.dll' for writing -- 'The process cannot access the file 'D:\Build\++UE4\Sync\Engine\Source\Programs\Enterprise\Datasmith\DatasmithRevitExporter\Resources\obj\Release\DatasmithRevitResources.dll' because it is being used by another process.' [D:\Build\++UE4\Sync\Engine\Source\Programs\Enterprise\Datasmith\DatasmithRevitExporter\Resources\DatasmithRevitResources.csproj]" ];
393 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
394 Вызывает Assert.AreEqual(3, logEvents.Count)
397 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Warning, KnownLogEvents.Microsoft)
398 Вызывает Assert.AreEqual("TL2012", logEvents[0].GetProperty("code").ToString())
399 Вызывает Assert.AreEqual("20", logEvents[0].GetProperty("line").ToString())
401 Объявляет — LogValue fileProperty0 = (LogValue)logEvents[0].GetProperty("file");
402 Вызывает Assert.AreEqual(@"SourceFile", fileProperty0.Type.ToString())
403 Вызывает Assert.AreEqual(@"Foo/Bar.txt", fileProperty0.Properties![LogEventPropertyName.RelativePath]?.ToString())
406 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 1, 1, LogLevel.Warning, KnownLogEvents.Microsoft)
407 Вызывает Assert.AreEqual("TL2034", logEvents[1].GetProperty("code").ToString())
408 Вызывает Assert.AreEqual("20", logEvents[1].GetProperty("line").ToString())
409 Вызывает Assert.AreEqual("30", logEvents[1].GetProperty("column").ToString())
411 Объявляет — LogValue fileProperty1 = logEvents[1].GetProperty<LogValue>("file");
412 Вызывает Assert.AreEqual(@"SourceFile", fileProperty1.Type.ToString())
413 Вызывает Assert.AreEqual(@"Foo/Bar.txt", fileProperty1.Properties![LogEventPropertyName.RelativePath]?.ToString())
416 Вызывает CheckEventGroup(logEvents.Slice(2, 1), 2, 1, LogLevel.Error, KnownLogEvents.Microsoft)
417 Вызывает Assert.AreEqual("CS2012", logEvents[2].GetProperty("code").ToString())
418 Вызывает Assert.AreEqual("CSC", logEvents[2].GetProperty("tool").ToString())
```

<a id="sym-14861"></a>

## CompileWarningErrorMacroMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 423 · method

```
CompileWarningErrorMacroMatcher()
```

AST · строки 423–441

```
427 Объявляет — string[] lines = [ MakeAbsolutePath(@"Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp") + @"(249): warning: Some developer's custom warning message.", MakeAbsolutePath(@"Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp") + @"(250): error: Some developer's custom error message.", ];
433 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
434 Вызывает Assert.AreEqual(2, logEvents.Count)
436 Вызывает Assert.AreEqual(LogLevel.Warning, logEvents[0].Level)
437 Вызывает Assert.AreEqual(KnownLogEvents.Compiler, logEvents[0].Id)
438 Вызывает Assert.AreEqual(LogLevel.Error, logEvents[1].Level)
439 Вызывает Assert.AreEqual(KnownLogEvents.Compiler, logEvents[1].Id)
```

<a id="sym-14862"></a>

## WarningsAsErrorsEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 444 · method

```
WarningsAsErrorsEventMatcher()
```

AST · строки 444–476

```
448 Объявляет — string[] lines = [ MakeAbsolutePath(@"Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp") + @"(249): error C2220: the following warning is treated as an error", MakeAbsolutePath(@"Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp") + @"(249): warning C4996: 'UEditorLevelLibrary::PilotLevelActor': The Editor Scripting Utilities Plugin is deprecated - Use the function in Level Editor Subsystem Please update your code to the new API before upgrading to the next release, otherwise your project will no longer compile.", @"..\Plugins\Editor\EditorScriptingUtilities\Source\EditorScriptingUtilities\Public\EditorLevelLibrary.h(122): note: see declaration of 'UEditorLevelLibrary::PilotLevelActor'", MakeAbsolutePath(@"Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp") + @"(314): warning C4996: 'UEditorLevelLibrary::EditorSetGameView': The Editor Scripting Utilities Plugin is deprecated - Use the function in Level Editor Subsystem Please update your code to the new API before upgrading to the next release, otherwise your project will no longer compile.", @"..\Plugins\Editor\EditorScriptingUtilities\Source\EditorScriptingUtilities\Public\EditorLevelLibrary.h(190): note: see declaration of 'UEditorLevelLibrary::EditorSetGameView'" ];
457 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
458 Вызывает Assert.AreEqual(5, logEvents.Count)
459 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Error, KnownLogEvents.Compiler)
460 Вызывает CheckEventGroup(logEvents.Slice(1, 2), 1, 2, LogLevel.Error, KnownLogEvents.Compiler)
461 Вызывает CheckEventGroup(logEvents.Slice(3, 2), 3, 2, LogLevel.Error, KnownLogEvents.Compiler)
463 Объявляет — LogEvent logEvent = logEvents[1];
464 Вызывает Assert.AreEqual("C4996", logEvent.GetProperty("code").ToString())
465 Вызывает Assert.AreEqual(LogLevel.Error, logEvent.Level)
472 Объявляет — LogValue noteProperty1 = logEvents[2].GetProperty<LogValue>("file");
473 Вызывает Assert.AreEqual(@"SourceFile", noteProperty1.Type.ToString())
474 Вызывает Assert.AreEqual(@"//UE4/Main/Engine/Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/Public/EditorLevelLibrary.h@12345", noteProperty1.Properties![LogEventPropertyName.DepotPath]?.ToString())
```

<a id="sym-14863"></a>

## AssetLogEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 479 · method

```
AssetLogEventMatcher()
```

AST · строки 479–494

```
481 Объявляет — string[] lines = [ @"LogBlueprint: Warning: [AssetLog] " + MakeAbsolutePath(@"QAGame\Plugins\NiagaraFluids\Content\Blueprints\Phsyarum_BP.uasset") + @": [Compiler] Fill Texture 2D : Usage of 'Fill Texture 2D' has been deprecated. This function has been replaced by object user variables on the emitter to specify render targets to fill with data.", ];
486 Объявляет — List<LogEvent> events = Parse(String.Join("\n", lines));
487 Вызывает Assert.AreEqual(1, events.Count)
488 Вызывает Assert.AreEqual(events[0].Id, KnownLogEvents.Engine_AssetLog)
490 Объявляет — LogValue assetProperty = events[0].GetProperty<LogValue>("asset");
491 Вызывает Assert.AreEqual(new Utf8String("Asset"), assetProperty.Type)
492 Вызывает Assert.AreEqual(@"//UE4/Main/QAGame/Plugins/NiagaraFluids/Content/Blueprints/Phsyarum_BP.uasset@12345", assetProperty.Properties![LogEventPropertyName.DepotPath]?.ToString())
493 Вызывает Assert.AreEqual(@"QAGame/Plugins/NiagaraFluids/Content/Blueprints/Phsyarum_BP.uasset", assetProperty.Properties![LogEventPropertyName.RelativePath]?.ToString())
```

<a id="sym-14864"></a>

## SourceFileLineEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 497 · method

```
SourceFileLineEventMatcher()
```

AST · строки 497–505

```
499 Объявляет — List<LogEvent> logEvents = Parse("ERROR: C:\\Horde\\InstalledEngineBuild.xml(50): Some error");
500 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.AutomationTool_SourceFileLine)
502 Вызывает Assert.AreEqual("ERROR", logEvents[0].GetProperty("severity").ToString())
503 Вызывает Assert.AreEqual("C:\\Horde\\InstalledEngineBuild.xml", logEvents[0].GetProperty("file").ToString())
504 Вызывает Assert.AreEqual("50", logEvents[0].GetProperty("line").ToString())
```

<a id="sym-14865"></a>

## SourceFileEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 508 · method

```
SourceFileEventMatcher()
```

AST · строки 508–515

```
510 Объявляет — List<LogEvent> logEvents = Parse("  WARNING: Engine\\Plugins\\Test\\Foo.cpp: Missing copyright boilerplate");
511 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Warning, KnownLogEvents.AutomationTool_MissingCopyright)
513 Вызывает Assert.AreEqual("WARNING", logEvents[0].GetProperty("severity").ToString())
514 Вызывает Assert.AreEqual("Engine\\Plugins\\Test\\Foo.cpp", logEvents[0].GetProperty("file").ToString())
```

<a id="sym-14866"></a>

## MSBuildEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 518 · method

```
MSBuildEventMatcher()
```

AST · строки 518–524

```
520 Объявляет — List<LogEvent> logEvents = Parse(@"  C:\Program Files (x86)\Microsoft Visual Studio\2019\BuildTools\MSBuild\Current\Bin\Microsoft.Common.CurrentVersion.targets(4207,5): warning MSB3026: Could not copy ""obj\Development\DotNETUtilities.dll"" to ""..\..\..\..\Binaries\DotNET\DotNETUtilities.dll"". Beginning retry 2 in 1000ms. The process cannot access the file '..\..\..\..\Binaries\DotNET\DotNETUtilities.dll' because it is being used by another process. The file is locked by: ""UnrealAutomationTool(13236)"" [" + MakeAbsolutePath(@"Engine\Source\Programs\DotNETCommon\DotNETUtilities\DotNETUtilities.csproj") + @"]");
521 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Information, KnownLogEvents.Systemic_MSBuild)
523 Вызывает Assert.AreEqual("warning", logEvents[0].GetProperty("severity").ToString())
```

<a id="sym-14867"></a>

## MonoEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 527 · method

```
MonoEventMatcher()
```

AST · строки 527–537

```
529 Объявляет — string[] lines = [ @"Running: sh -c 'xbuild ""/Users/build/Build/++UE4/Sync/Engine/Source/Programs/AutomationTool/Gauntlet/Gauntlet.Automation.csproj"" /verbosity:quiet /nologo /target:Build  /p:Platform=AnyCPU  /p:Configuration=Development  /p:EngineDir=/Users/build/Build/++UE4/Sync/Engine /p:TreatWarningsAsErrors=false /p:NoWarn=""612,618,672,1591"" /p:BuildProjectReferences=true /p:DefineConstants=MONO /p:DefineConstants=__MonoCS__ /verbosity:quiet /nologo |grep -i error; if [ $? -ne 1 ]; then exit 1; else exit 0; fi'", @"  /Users/build/Build/++UE4/Sync/Engine/Source/Programs/AutomationTool/Gauntlet/Gauntlet.Automation.csproj: error : /Users/build/Build/++UE4/Sync/Engine/Source/Programs/AutomationTool/Gauntlet/Gauntlet.Automation.csproj: /Users/build/Build/++UE4/Sync/Engine/Source/Programs/AutomationTool/Gauntlet/Gauntlet.Automation.csproj could not import ""../../../../Platforms/*/Source/Programs/AutomationTool/Gauntlet/*.Gauntlet.targets""", ];
535 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
536 Вызывает CheckEventGroup(logEvents, 1, 1, LogLevel.Error, KnownLogEvents.Generic)
```

<a id="sym-14868"></a>

## AndroidGradleErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 540 · method

```
AndroidGradleErrorMatcher()
```

AST · строки 540–598

```
542 Объявляет — string[] lines = [ @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #0: shutdown", @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #1: shutdown", @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #2: shutdown", @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #3: shutdown", @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #4: shutdown", @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #5: shutdown", @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #6: shutdown", @"    AAPT2 aapt2-4.0.0-6051327-windows Daemon #7: shutdown", @"", @"    FAILURE: Build failed with an exception.", @"", @"    * What went wrong:", @"    Execution failed for task ':app:buildUeDevelopmentDebugPreBundle'.", @"    > Required array size too large", @"", @"    * Try:", @"    Run with --debug option to get more log output. Run with --scan to get full insights.", @"", @"    * Exception is:", @"    org.gradle.api.tasks.TaskExecutionException: Execution failed for task ':app:buildUeDevelopmentDebugPreBundle'.", @"    	at org.gradle.api.internal.tasks.execution.ExecuteActionsTaskExecuter.lambda$executeIfValid$1(ExecuteActionsTaskExecuter.java:205)", @"    	at org.gradle.internal.Try$Failure.ifSuccessfulOrElse(Try.java:263)", @"    	at org.gradle.api.internal.tasks.execution.ExecuteActionsTaskExecuter.executeIfValid(ExecuteActionsTaskExecuter.java:203)", @"    	at org.gradle.api.internal.tasks.execution.ExecuteActionsTaskExecuter.execute(ExecuteActionsTaskExecuter.java:184)", @"    	at org.gradle.api.internal.tasks.execution.CleanupStaleOutputsExecuter.execute(CleanupStaleOutputsExecuter.java:109)", @"    	at org.gradle.api.internal.tasks.execution.FinalizePropertiesTaskExecuter.execute(FinalizePropertiesTaskExecuter.java:46)", @"    	at org.gradle.api.internal.tasks.execution.ResolveTaskExecutionModeExecuter.execute(ResolveTaskExecutionModeExecuter.java:62)", @"    	at org.gradle.api.internal.tasks.execution.SkipTaskWithNoActionsExecuter.execute(SkipTaskWithNoActionsExecuter.java:57)", @"    	at org.gradle.api.internal.tasks.execution.SkipOnlyIfTaskExecuter.execute(SkipOnlyIfTaskExecuter.java:56)", @"    	at org.gradle.api.internal.tasks.execution.CatchExceptionTaskExecuter.execute(CatchExceptionTaskExecuter.java:36)", @"    	at org.gradle.api.internal.tasks.execution.EventFiringTaskExecuter$1.executeTask(EventFiringTaskExecuter.java:77)", @"    	at org.gradle.api.internal.tasks.execution.EventFiringTaskExecuter$1.call(EventFiringTaskExecuter.java:55)", @"    	at org.gradle.api.internal.tasks.execution.EventFiringTaskExecuter$1.call(EventFiringTaskExecuter.java:52)", @"    	at org.gradle.internal.operations.DefaultBuildOperationExecutor$CallableBuildOperationWorker.execute(DefaultBuildOperationExecutor.java:416)", @"    	at org.gradle.internal.operations.DefaultBuildOperationExecutor$CallableBuildOperationWorker.execute(DefaultBuildOperationExecutor.java:406)", @"    	at org.gradle.internal.operations.DefaultBuildOperationExecutor$1.execute(DefaultBuildOperationExecutor.java:165)", @"    	at org.gradle.internal.operations.DefaultBuildOperationExecutor.execute(DefaultBuildOperationExecutor.java:250)", @"    	at org.gradle.internal.operations.DefaultBuildOperationExecutor.execute(DefaultBuildOperationExecutor.java:158)", @"    	at org.gradle.internal.operations.DefaultBuildOperationExecutor.call(DefaultBuildOperationExecutor.java:102)", @"    	at org.gradle.internal.operations.DelegatingBuildOperationExecutor.call(DelegatingBuildOperationExecutor.java:36)", @"    	at org.gradle.api.internal.tasks.execution.EventFiringTaskExecuter.execute(EventFiringTaskExecuter.java:52)", @"    	at org.gradle.execution.plan.LocalTaskNodeExecutor.execute(LocalTaskNodeExecutor.java:41)", @"", @"    Something else" ];
590 Объявляет — List<LogEvent> logEvents = Parse(lines);
591 Вызывает Assert.AreEqual(33, logEvents.Count)
592 Цикл — for (int idx = 0; idx < 33; idx++)
594   Вызывает Assert.AreEqual(LogLevel.Error, logEvents[idx].Level)
596 Вызывает Assert.AreEqual(9, logEvents[0].GetProperty(LogLine))
597 Вызывает Assert.AreEqual(lines.Length, logEvents[0].GetProperty<int>(LogLine) + logEvents[0].LineCount + 2)
```

<a id="sym-14869"></a>

## SuspendLogParsing

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 601 · method

```
SuspendLogParsing()
```

AST · строки 601–612

```
603 Объявляет — string[] lines = [ @"  <-- Suspend Log Parsing -->", @"  Error: File Copy failed with Could not find a part of the path 'P:\Builds\Automation\ShooterGame\Logs\++ShooterGame+Release-14.60\CL-14584315\ShooterGame.QuickSmokeAthena_(Win64_Development_Client)\Client\Saved\Settings\ShooterGame\Saved\Config\CrashReportClient\UE4CC-Win64-C4477473430A2DD50ABDD297FF7811CD\CrashReportClient.ini'..", @"  <-- Resume Log Parsing -->" ];
610 Объявляет — List<LogEvent> logEvents = Parse(lines);
611 Вызывает Assert.AreEqual(0, logEvents.Count)
```

<a id="sym-14870"></a>

## DockerWarningMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 615 · method

```
DockerWarningMatcher()
```

AST · строки 615–632

```
617 Объявляет — string[] lines = [ @"#14 8.477 cc -O2 -Wall -DLUA_ANSI -DENABLE_CJSON_GLOBAL -DREDIS_STATIC=''    -c -o lauxlib.o lauxlib.c", @"#14 8.499 lauxlib.c: In function 'luaL_loadfile':", @"#14 8.499 lauxlib.c:577:4: warning: this 'while' clause does not guard... [-Wmisleading-indentation]", @"#14 8.499     while ((c = getc(lf.f)) != EOF && c != LUA_SIGNATURE[0]) ;", @"#14 8.499     ^~~~~", @"#14 8.499 lauxlib.c:578:5: note: ...this statement, but the latter is misleadingly indented as if it were guarded by the 'while'", @"#14 8.499      lf.extraline = 0;", @"#14 8.499      ^~", @"#14 8.643 cc -O2 -Wall -DLUA_ANSI -DENABLE_CJSON_GLOBAL -DREDIS_STATIC=''    -c -o lbaselib.o lbaselib.c", ];
630 Объявляет — List<LogEvent> logEvents = Parse(lines);
631 Вызывает CheckEventGroup(logEvents, 2, 1, LogLevel.Warning, KnownLogEvents.Compiler)
```

<a id="sym-14871"></a>

## DockerErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 635 · method

```
DockerErrorMatcher()
```

AST · строки 635–647

```
637 Объявляет — string[] lines = [ @"  #14 9.301 cc -O2 -Wall -DLUA_ANSI -DENABLE_CJSON_GLOBAL -DREDIS_STATIC=''    -c -o lua.o lua.c", @"  #14 9.419 cc -o lua  lua.o liblua.a -lm", @"  #14 9.447 /usr/bin/ld: liblua.a(loslib.o): in function `os_tmpname':", @"  #14 9.447 loslib.c:(.text+0x280): warning: the use of `tmpnam' is dangerous, better use `mkstemp'", @"  #14 9.448 cc -O2 -Wall -DLUA_ANSI -DENABLE_CJSON_GLOBAL -DREDIS_STATIC=''    -c -o luac.o luac.c" ];
645 Объявляет — List<LogEvent> logEvents = Parse(lines);
646 Вызывает CheckEventGroup(logEvents, 2, 2, LogLevel.Warning, KnownLogEvents.Linker)
```

<a id="sym-14872"></a>

## DockerDiskSpaceMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 650 · method

```
DockerDiskSpaceMatcher()
```

AST · строки 650–661

```
652 Объявляет — string[] lines = [ @"  Horde.Server -> /app/out/", @"Error processing tar file(exit status 1): write /app/Source/Programs/Horde/Horde.Server/obj/Release/net6.0/Horde.Server.dll: no space left on device", @"Took 32.59s to run docker, ExitCode=1", ];
659 Объявляет — List<LogEvent> logEvents = Parse(lines);
660 Вызывает CheckEventGroup(logEvents, 1, 1, LogLevel.Error, KnownLogEvents.Systemic_OutOfDiskSpace)
```

<a id="sym-14873"></a>

## SystemicErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 664 · method

```
SystemicErrorMatcher()
```

AST · строки 664–673

```
666 Объявляет — string[] lines = [ @"    LogDerivedDataCache: Warning: Access to //epicgames.net/root/DDC-Global-UE4 appears to be slow. 'Touch' will be disabled and queries/writes will be limited." ];
671 Объявляет — List<LogEvent> logEvents = Parse(lines);
672 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Information, KnownLogEvents.Systemic_SlowDDC)
```

<a id="sym-14874"></a>

## SystemicErrorMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 676 · method

```
SystemicErrorMatcher2()
```

AST · строки 676–685

```
678 Объявляет — string[] lines = [ @"LogDerivedDataCache: Warning: //amznfsxahfo0vod.epicgames.net/share/DDC: Loading //amznfsxahfo0vod.epicgames.net/share/DDC/Buckets/Test/d2/31/fca1bb2ff10d802e76beb932c2d43a2d539e.udd from 'CacheRecord' is very slow (0.00 MiB/s); consider disabling this cache store." ];
683 Объявляет — List<LogEvent> logEvents = Parse(lines);
684 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Information, KnownLogEvents.Systemic_SlowDDC)
```

<a id="sym-14875"></a>

## LogChannelMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 688 · method

```
LogChannelMatcher()
```

AST · строки 688–713

```
690 Объявляет — string[] lines = [ @"Execution of commandlet took:  749.68 seconds", @"LogShooterGAme: Error: Serialized Class /Script/Engine.AnimSequence for a property of Class /Script/Engine.BlendSpace. Reference will be nulled.", @"    Property = ObjectProperty /Game/Animation/Game/Enemies/HuskHusky/HuskyHusk_AnimBlueprint.HuskyHusk_AnimBlueprint_C:AnimBlueprintGeneratedConstantData:ObjectProperty_358", @"    Item = AnimSequence /Game/Animation/Game/Enemies/HuskyHusk_Riot/Locomotion/Idle/Idle_Shield.Idle_Shield", @"LogDataAssetDirectoryExporter: Display: 'Platform' property is of type: string", @"Took 0.17187880000000003s to run p4.exe, ExitCode=0" ];
701 Объявляет — List<LogEvent> logEvents = Parse(lines);
702 Вызывает Assert.AreEqual(4, logEvents.Count)
703 Вызывает CheckEventGroup(logEvents.Slice(0, 3), 1, 3, LogLevel.Error, KnownLogEvents.Engine_LogChannel, false)
704 Вызывает CheckEventGroup(logEvents.Slice(3, 1), 4, 1, LogLevel.Information, KnownLogEvents.Engine_LogChannel, false)
708 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines).Replace("Error:", "Warning:", StringComparison.Ordinal));
709 Вызывает Assert.AreEqual(4, logEvents.Count)
710 Вызывает CheckEventGroup(logEvents.Slice(0, 3), 1, 3, LogLevel.Warning, KnownLogEvents.Engine_LogChannel, false)
711 Вызывает CheckEventGroup(logEvents.Slice(3, 1), 4, 1, LogLevel.Information, KnownLogEvents.Engine_LogChannel, false)
```

<a id="sym-14876"></a>

## LogChannelMatcher_CrashCallstackGrouping

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 716 · method

```
LogChannelMatcher_CrashCallstackGrouping()
```

AST · строки 716–735

```
719 Объявляет — string[] lines = [ @"LogWindows: Error: === Critical error: ===", @"LogWindows: Error:", @"LogWindows: Error: Assertion failed: Pair != nullptr [File:Map.h] [Line: 728]", @"LogWindows: Error:", @"LogWindows: Error: [Callstack] 0x00007ffe5b17b248 UnrealEditor-Core.dll!FDebug::CheckVerifyFailedImpl2() []", @"LogWindows: Error: [Callstack] 0x00007ffe589a608c UnrealEditor-Engine.dll!UWorld::Tick() []", @"LogWindows: Error: [Callstack] 0x00007ffe89f44cb0 KERNEL32.DLL!UnknownFunction []", @"LogWindows: Error:", @"LogWindows: Error:", ];
732 Объявляет — List<LogEvent> logEvents = Parse(lines);
734 Вызывает CheckEventGroup(logEvents, 0, 9, LogLevel.Error, KnownLogEvents.Engine_LogChannel)
```

<a id="sym-14877"></a>

## LogChannelMatcher_TrailingBlankConsumptionStopsAtRealContent

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 738 · method

```
LogChannelMatcher_TrailingBlankConsumptionStopsAtRealContent()
```

AST · строки 738–757

```
741 Объявляет — string[] lines = [ @"LogWindows: Error: === Critical error: ===", @"LogWindows: Error:", @"LogWindows: Error: Assertion failed: Pair != nullptr [File:Map.h] [Line: 728]", @"LogWindows: Error: [Callstack] 0x00007ffe5b17b248 UnrealEditor-Core.dll!FDebug::CheckVerifyFailedImpl2() []", @"LogWindows: Error: [Callstack] 0x00007ffe89f44cb0 KERNEL32.DLL!UnknownFunction []", @"LogWindows: Error:", @"LogWindows: Error: A completely unrelated error message", ];
752 Объявляет — List<LogEvent> logEvents = Parse(lines);
754 Вызывает CheckEventGroup(logEvents.Slice(0, 6), 0, 6, LogLevel.Error, KnownLogEvents.Engine_LogChannel)
756 Вызывает CheckEventGroup(logEvents.Slice(6, 1), 6, 1, LogLevel.Error, KnownLogEvents.Engine_LogChannel)
```

<a id="sym-14878"></a>

## LogChannelMatcher_CallstackOnlyGrouping

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 760 · method

```
LogChannelMatcher_CallstackOnlyGrouping()
```

AST · строки 760–774

```
763 Объявляет — string[] lines = [ @"LogWindows: Error: [Callstack] 0x00007ffe5b17b248 UnrealEditor-Core.dll!FDebug::CheckVerifyFailedImpl2() []", @"LogWindows: Error: [Callstack] 0x00007ffe589a608c UnrealEditor-Engine.dll!UWorld::Tick() []", @"LogWindows: Error: [Callstack] 0x00007ffe89f44cb0 KERNEL32.DLL!UnknownFunction []", @"LogWindows: Error:", ];
771 Объявляет — List<LogEvent> logEvents = Parse(lines);
773 Вызывает CheckEventGroup(logEvents, 0, 4, LogLevel.Error, KnownLogEvents.Engine_LogChannel)
```

<a id="sym-14879"></a>

## LogChannelMatcher_CrashHeaderWithoutCallstackFallsThrough

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 777 · method

```
LogChannelMatcher_CrashHeaderWithoutCallstackFallsThrough()
```

AST · строки 777–791

```
780 Объявляет — string[] lines = [ @"LogWindows: Error: === Critical error: ===", @"LogWindows: Error: Some other error info", ];
786 Объявляет — List<LogEvent> logEvents = Parse(lines);
788 Вызывает Assert.AreEqual(2, logEvents.Count)
789 Вызывает Assert.AreEqual(KnownLogEvents.Engine_LogChannel, logEvents[0].Id)
790 Вызывает Assert.AreEqual(KnownLogEvents.Engine_LogChannel, logEvents[1].Id)
```

<a id="sym-14880"></a>

## ShaderEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 794 · method

```
ShaderEventMatcher()
```

AST · строки 794–813

```
796 Объявляет — string[] lines = [ @"LogCook: Display: Cook Diagnostics: OpenFileHandles=10353, VirtualMemory=20078MiB", @"LogShaderCompilers: Warning: Failed to compile Material /Game/Crowd/Character/Shared/Materials/MetaHuman/M_Crowd_Head_v2.M_Crowd_Head_v2 for platform SF_XSX_SM6, Default Material will be used in game.", @"  error:validation errors", @"  error:Root Signature in DXIL container is not compatible with shader.", @"  error:Shader SRV descriptor range (RegisterSpace=0, NumDescriptors=1, BaseShaderRegister=64) is not fully bound in root signature.", @"Validation failed.", @"  Shader compile failed", @"LogCook: Display: Excluding /Interchange/gltf/MaterialInstances/MI_ClearCoat_Mask_DS" ];
809 Объявляет — List<LogEvent> logEvents = Parse(lines);
810 Вызывает Assert.AreEqual(8, logEvents.Count)
811 Вызывает CheckEventGroup(logEvents.Slice(1, 6), 1, 6, LogLevel.Warning, KnownLogEvents.Engine_ShaderCompiler)
```

<a id="sym-14881"></a>

## ShaderEventMatcherWithFilePaths

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 816 · method

```
ShaderEventMatcherWithFilePaths()
```

AST · строки 816–845

```
818 Объявляет — string[] lines = [ @"LogCook: Display: Cook Diagnostics: OpenFileHandles=10353, VirtualMemory=20078MiB", @"LogShaderCompilers: Warning: Failed to compile Material /MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial.PointSetOverlaidComponentMaterial for platform SF_PS5, Default Material will be used in game.", @"D:\build\U5M+Inc\Sync\Engine\Shaders\Private\LocalVertexFactory.ush(731:11): Shader FLumenCardVS, Permutation 0, VF FLocalVertexFactory:", @"    /Engine/Private/LocalVertexFactory.ush(731:11): (error, code:5430) - 'FMaterialVertexParameters' does not contain a member named 'TexCoords'", @"D:\build\U5M+Inc\Sync\Engine\Shaders\Private\MaterialTemplate.ush(4282:31): Shader TBasePassVSFNoLightMapPolicy, Permutation 0, VF FLocalVertexFactory:", @"    /Engine/Generated/Material.ush(4282:31): (error, code:5430) - 'FMaterialVertexParameters' does not contain a member named 'TexCoords'", @"Internal Error!", @"    PointSetOverlaidComponentMaterial_6dd3f421e64e95eb/Default/StandardVelocityPipeline/FLocalVertexFactory/TVelocityPS<EVelocityPassMode::Velocity_Standard>/0:/Engine/Private/VelocityShader.usf|MainPixelShader VF 'FLocalVertexFactory' Type 'TVelocityPS<EVelocityPassMode::Velocity_Standard>' '/Engine/Private/VelocityShader.usf' Entry 'MainPixelShader' Permutation 0", @"D:\build\U5M+Inc\Sync\Engine\Shaders\Private\MaterialTemplate.ush(4353:31): Shader TVelocityVS<EVelocityPassMode::Velocity_Standard>, Permutation 0, VF FLocalVertexFactory:", @"    /Engine/Generated/Material.ush(4353:31): (error, code:5430) - 'FMaterialVertexParameters' does not contain a member named 'TexCoords'", @"LogCook: Display: Excluding /Interchange/gltf/MaterialInstances/MI_ClearCoat_Mask_DS" ];
834 Объявляет — List<LogEvent> logEvents = Parse(lines);
835 Вызывает Assert.AreEqual(11, logEvents.Count)
836 Вызывает CheckEventGroup(logEvents.Slice(1, 9), 1, 9, LogLevel.Warning, KnownLogEvents.Engine_ShaderCompiler)
839 Объявляет — LogEvent shaderEvent = logEvents[1];
840 Вызывает Assert.IsNotNull(shaderEvent.Properties)
841 Объявляет — object? materialValue;
842 Вызывает Assert.IsTrue(shaderEvent.TryGetProperty("material", out materialValue))
843 Вызывает Assert.AreEqual("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial.PointSetOverlaidComponentMaterial", materialValue)
```

<a id="sym-14882"></a>

## ShaderEventMatcherWithoutMaterialProperty

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 848 · method

```
ShaderEventMatcherWithoutMaterialProperty()
```

AST · строки 848–867

```
851 Объявляет — string[] lines = [ @"LogShaderCompilers: Error: Shader compilation failed due to syntax error", @"  error: expected ';' at end of declaration", ];
858 Объявляет — List<LogEvent> logEvents = Parse(lines);
859 Вызывает Assert.AreEqual(2, logEvents.Count)
860 Вызывает CheckEventGroup(logEvents.Slice(0, 2), 0, 2, LogLevel.Error, KnownLogEvents.Engine_ShaderCompiler)
863 Объявляет — LogEvent shaderEvent = logEvents[0];
864 Объявляет — bool hasMaterial = shaderEvent.TryGetProperty("material", out _);
865 Вызывает Assert.IsFalse(hasMaterial)
```

<a id="sym-14883"></a>

## WorldLeakErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 870 · method

```
WorldLeakErrorMatcher()
```

AST · строки 870–914

```
872 Объявляет — string[] lines = [ @"====Fatal World Leaks====", @"Logging first error, check logs for additional information", @" (root)  ReplicationSystem /Engine/Transient.ReplicationSystem_2147482646", @" -> ReplicationSystem /Engine/Transient.ReplicationSystem_2147482646::AddReferencedObjects( Inventory /VKEdit/Maps/VKEdit_EmptyOcean_VolumeSupport.VKEdit_EmptyOcean_VolumeSupport:PersistentLevel.Inventory_2147482634)", @"    ^ UE::ReferenceChainSearch::FReferenceInfoSearch::HandleObjectReference() [D:\build\++Fortnite\Sync\Engine\Source\Runtime\CoreUObject\Private\UObject\ReferenceChainSearch.cpp:1111]", @"    ^ UE::ReferenceChainSearch::TReferenceSearchBase<UE::ReferenceChainSearch::FReferenceInfoSearch>::FCollector<1>::HandleObjectReference() [D:\build\++Fortnite\Sync\Engine\Source\Runtime\CoreUObject\Private\UObject\ReferenceChainSearch.cpp:294]", @"    ^ UE::Net::Private::FNetRefHandleManager::AddReferencedObjects() [D:\build\++Fortnite\Sync\Engine\Source\Runtime\Experimental\Iris\Core\Private\Iris\ReplicationSystem\NetRefHandleManager.cpp:1006]", @"    ^ UReplicationSystem::AddReferencedObjects() [D:\build\++Fortnite\Sync\Engine\Source\Runtime\Experimental\Iris\Core\Private\Iris\ReplicationSystem\ReplicationSystem.cpp:2000]", @"  -> FRepAttachment AActor::AttachmentReplication = (Garbage)  ItemDefinition TrashedPackage_6.SceneGraphTestAll:PersistentLevel", @"      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^", @"      ^ This reference is preventing the old Package from being GC'd ^", @"   -> UObject* UObject::Outer = (Garbage)  Entity TrashedPackage_6.SceneGraphTestAll:PersistentLevel.EntityLevel.LevelEntity.TestRunnerEntity_a89kqscjbr3h2_1411022840.__verse_0x205E5BD6_SpawnedTestsParent.Entity_2147482643.Entity_2147482627.Entity_2147482626", @"    -> UObject* UObject::Outer = (Garbage)  Entity TrashedPackage_6.SceneGraphTestAll:PersistentLevel.EntityLevel.LevelEntity.TestRunnerEntity_a89kqscjbr3h2_1411022840.__verse_0x205E5BD6_SpawnedTestsParent.Entity_2147482643.Entity_2147482627", @"     -> UObject* UObject::Outer = (Garbage)  Entity TrashedPackage_6.SceneGraphTestAll:PersistentLevel.EntityLevel.LevelEntity.TestRunnerEntity_a89kqscjbr3h2_1411022840.__verse_0x205E5BD6_SpawnedTestsParent.Entity_2147482643", @"      -> TArray UBaseEntity::Components = (Garbage)  InventoryComponent-test_item_component TrashedPackage_6.SceneGraphTestAll:PersistentLevel.EntityLevel.LevelEntity.TestRunnerEntity_a89kqscjbr3h2_1411022840.__verse_0x205E5BD6_SpawnedTestsParent.Entity_2147482643.InventoryComponent-test_item_component_2147482645", @"       -> VerseFramework-test_runner* InventoryComponent-test_item_component::__verse_0xA5B0284C_TestRunner = (Garbage)  VerseFramework-test_runner TrashedPackage_6.SceneGraphTestAll:PersistentLevel.EntityLevel.LevelEntity.TestRunnerEntity_a89kqscjbr3h2_1411022840.Common-test_runner_component_0.__verse_0xD5B44017_TestRunner", @"        -> Testing_test_reporter* VerseFramework-test_runner::__verse_0xDAD3C0EC_TestReporter = (Garbage)  Transform_Component-transform_test_component TrashedPackage_6.SceneGraphTestAll:PersistentLevel.EntityLevel.LevelEntity.TestRunnerEntity_a89kqscjbr3h2_1411022840.TransformTestsComponent_muafflgtthtr_1126706970.Prefab_TransformTests_C_2147482643.Transform_Component-transform_test_component_0", @"         -> UObject* UObject::Class =  VerseClass /227b7966-42b3-ed50-c624-9d838b2f4d78/_Verse.Transform_Component-transform_test_component", @"          -> VerseClass /227b7966-42b3-ed50-c624-9d838b2f4d78/_Verse.Transform_Component-transform_test_component::AddReferencedObjects( VerseFunction /227b7966-42b3-ed50-c624-9d838b2f4d78/_Verse.Transform_Component-transform_test_component:_L_2finvaliddomain_2fSceneGraphTestAll_2fTransform__Component_2ftransform__test__component_N_RTestTransformComponent__SpawnLocalTransform)", @"             ^ UE::ReferenceChainSearch::FReferenceInfoSearch::HandleObjectReference() [D:\build\++Fortnite\Sync\Engine\Source\Runtime\CoreUObject\Private\UObject\ReferenceChainSearch.cpp:1111]", @"             ^ UE::ReferenceChainSearch::TReferenceSearchBase<UE::ReferenceChainSearch::FReferenceInfoSearch>::FCollector<1>::HandleObjectReference() [D:\build\++Fortnite\Sync\Engine\Source\Runtime\CoreUObject\Private\UObject\ReferenceChainSearch.cpp:294]", @"             ^ UClass::AddReferencedObjects() [D:\build\++Fortnite\Sync\Engine\Source\Runtime\CoreUObject\Private\UObject\Class.cpp:4837]", @"           -> UObject* UVerseFunction::ScriptAndPropertyObjectReferences =  BlueprintGeneratedClass /227b7966-42b3-ed50-c624-9d838b2f4d78/Transform_Component/Prefab_TransformTests.Prefab_TransformTests_C", @"            -> UObject* UObject::Outer =  Package /227b7966-42b3-ed50-c624-9d838b2f4d78/Transform_Component/Prefab_TransformTests", @"====End Fatal World Leaks====", ];
901 Объявляет — List<LogEvent> logEvents = Parse(lines);
902 Вызывает Assert.AreEqual(25, logEvents[0].LineCount)
903 Вызывает CheckEventGroup(logEvents, 0, 25, LogLevel.Error, KnownLogEvents.WorldLeak)
905 Вызывает Assert.AreEqual(@"D:\build\++Fortnite\Sync\Engine\Source\Runtime\CoreUObject\Private\UObject\ReferenceChainSearch.cpp", logEvents[4].GetProperty("SourceFile").ToString())
906 Вызывает Assert.AreEqual("1111", logEvents[4].GetProperty("Line").ToString())
909 Вызывает Assert.AreEqual("(root) ", logEvents[2].GetProperty("ObjectFlags").ToString())
910 Вызывает Assert.AreEqual("ReplicationSystem /Engine/Transient.ReplicationSystem_2147482646", logEvents[2].GetProperty("ObjectText").ToString())
913 Вызывает Assert.AreEqual("FRepAttachment AActor::AttachmentReplication = (Garbage)  ItemDefinition TrashedPackage_6.SceneGraphTestAll:PersistentLevel", logEvents[8].GetProperty("ObjectText").ToString())
```

<a id="sym-14884"></a>

## ThreadSanitizerErrorMatcher_NoMatch

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 917 · method

```
ThreadSanitizerErrorMatcher_NoMatch()
```

AST · строки 917–935

```
919 Объявляет — string[] lines = [ @"==================", @"WARNING: ThreadSanitizer: data race (pid=21089)", @"  Write of size 1 at 0x00004060ea38 by thread T25:", @"    #0 FPaths::IsStaged() /mnt/horde/++UE5/Sync/Engine/Source/./Runtime/Core/Private/Misc/Paths.cpp:172:33 (CitySampleEditor+0x2c0f2f44) (BuildId: 6622c84dbb6a946e)", @"", @"  Previous write of size 1 at 0x00004060ea38 by thread T20:", @"    #0 FPaths::IsStaged() /mnt/horde/++UE5/Sync/Engine/Source/./Runtime/Core/Private/Misc/Paths.cpp:172:33 (CitySampleEditor+0x2c0f2f44) (BuildId: 6622c84dbb6a946e)", ];
931 Объявляет — List<LogEvent> logEvents = Parse(lines);
932 Вызывает Assert.AreEqual(1, logEvents.Count)
933 Вызывает Assert.AreEqual(LogLevel.Warning, logEvents[0].Level)
934 Вызывает Assert.AreEqual(KnownLogEvents.AutomationTool_SourceFileLine, logEvents[0].Id)
```

<a id="sym-14885"></a>

## ThreadSanitizerErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 938 · method

```
ThreadSanitizerErrorMatcher()
```

AST · строки 938–979

```
940 Объявляет — string[] lines = [ @"==================", @"WARNING: ThreadSanitizer: data race (pid=21089)", @"  Write of size 1 at 0x00004060ea38 by thread T25:", @"    #0 FPaths::IsStaged() /mnt/horde/++UE5/Sync/Engine/Source/./Runtime/Core/Private/Misc/Paths.cpp:172:33 (CitySampleEditor+0x2c0f2f44) (BuildId: 6622c84dbb6a946e)", @"", @"  Previous write of size 1 at 0x00004060ea38 by thread T20:", @"    #0 FPaths::IsStaged() /mnt/horde/++UE5/Sync/Engine/Source/./Runtime/Core/Private/Misc/Paths.cpp:172:33 (CitySampleEditor+0x2c0f2f44) (BuildId: 6622c84dbb6a946e)", @"", @"  Location is global '??' at 0x000000000000 (CitySampleEditor+0x4060ea38)", @"", @"  Thread T25 'Backgro-ker #19' (tid=21138, running) created by thread T7 at:", @"    #0 pthread_create /src/build/llvm-src/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1048 (CitySampleEditor+0x10351c92) (BuildId: 6622c84dbb6a946e)", @"    #1 FRunnableThreadPThread::CreateThreadWithName(unsigned long*, pthread_attr_t*, void* (*)(void*), void*, char const*) /mnt/horde/++UE5/Sync/Engine/Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h:90:10 (CitySampleEditor+0x2bd32c50) (BuildId: 6622c84dbb6a946e)", @"", @"  Thread T20 'Backgro-ker #14' (tid=21133, running) created by thread T5 at:", @"    #0 pthread_create /src/build/llvm-src/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1048 (CitySampleEditor+0x10351c92) (BuildId: 6622c84dbb6a946e)", @"    #1 FRunnableThreadPThread::CreateThreadWithName(unsigned long*, pthread_attr_t*, void* (*)(void*), void*, char const*) /mnt/horde/++UE5/Sync/Engine/Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h:90:10 (CitySampleEditor+0x2bd32c50) (BuildId: 6622c84dbb6a946e)", @"", @"SUMMARY: ThreadSanitizer: data race /mnt/horde/++UE5/Sync/Engine/Source/./Runtime/Core/Private/Misc/Paths.cpp:172:33 in FPaths::IsStaged()", @"==================" ];
964 Объявляет — List<LogEvent> logEvents = Parse(lines);
965 Вызывает Assert.AreEqual(20, logEvents[0].LineCount)
966 Вызывает CheckEventGroup(logEvents, 0, 20, LogLevel.Warning, KnownLogEvents.Sanitizer_Thread)
968 Вызывает Assert.AreEqual("/mnt/horde/++UE5/Sync/Engine/Source/Runtime/Core/Private/HAL/PThreadRunnableThread.h", logEvents[12].GetProperty("SourceFile").ToString())
969 Вызывает Assert.AreEqual("90", logEvents[12].GetProperty("Line").ToString())
970 Вызывает Assert.AreEqual("10", logEvents[12].GetProperty("Column").ToString())
971 Вызывает Assert.AreEqual("FRunnableThreadPThread::CreateThreadWithName(unsigned long*, pthread_attr_t*, void* (*)(void*), void*, char const*)", logEvents[12].GetProperty("Symbol").ToString())
974 Вызывает Assert.AreEqual("/mnt/horde/++UE5/Sync/Engine/Source/./Runtime/Core/Private/Misc/Paths.cpp", logEvents[18].GetProperty("SummarySourceFile").ToString())
975 Вызывает Assert.AreEqual("172", logEvents[18].GetProperty("Line").ToString())
976 Вызывает Assert.AreEqual("33", logEvents[18].GetProperty("Column").ToString())
977 Вызывает Assert.AreEqual("FPaths::IsStaged()", logEvents[18].GetProperty("Symbol").ToString())
978 Вызывает Assert.AreEqual("data race", logEvents[18].GetProperty("SummaryReason").ToString())
```

<a id="sym-14886"></a>

## ThreadSanitizerErrorMatcher_SummaryWithSourceFileFromLibrary

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 982 · method

```
ThreadSanitizerErrorMatcher_SummaryWithSourceFileFromLibrary()
```

AST · строки 982–1002

```
984 Объявляет — string[] lines = [ @"==================", @"WARNING: ThreadSanitizer: data race (pid=66092)", @"SUMMARY: ThreadSanitizer: data race (/mnt/horde/++Fortnite/Sync/Samples/Showcases/CitySample/Binaries/Linux/../../../../../Engine/Binaries/ThirdParty/FreeImage/Linux/libfreeimage-3.18.0.so+0x3e5ad5) (BuildId: c695478f660e26fac50341783e39865323ee3eea) in std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>::find(char, unsigned long) const", @"==================" ];
992 Объявляет — List<LogEvent> logEvents = Parse(lines);
993 Вызывает Assert.AreEqual(4, logEvents[0].LineCount)
994 Вызывает CheckEventGroup(logEvents, 0, 4, LogLevel.Warning, KnownLogEvents.Sanitizer_Thread)
997 Объявляет — const int SummaryIndex = 2;
998 Вызывает Assert.IsTrue(logEvents[SummaryIndex].Message.StartsWith("SUMMARY: ThreadSanitizer", StringComparison.Ordinal))
999 Вызывает Assert.AreEqual("/mnt/horde/++Fortnite/Sync/Samples/Showcases/CitySample/Binaries/Linux/../../../../../Engine/Binaries/ThirdParty/FreeImage/Linux/libfreeimage-3.18.0.so", logEvents[SummaryIndex].GetProperty("SummarySourceFile").ToString())
1000 Вызывает Assert.AreEqual("std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>::find(char, unsigned long) const", logEvents[SummaryIndex].GetProperty("Symbol").ToString())
1001 Вызывает Assert.AreEqual("data race", logEvents[SummaryIndex].GetProperty("SummaryReason").ToString())
```

<a id="sym-14887"></a>

## ThreadSanitizerErrorMatcher_SummaryWithSourceFileFromLibrary_NoSymbolInformation

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1005 · method

```
ThreadSanitizerErrorMatcher_SummaryWithSourceFileFromLibrary_NoSymbolInformation()
```

AST · строки 1005–1025

```
1007 Объявляет — string[] lines = [ @"==================", @"WARNING: ThreadSanitizer: data race (pid=66092)", @"SUMMARY: ThreadSanitizer: data race (/mnt/horde/++Fortnite/Sync/Samples/Showcases/CitySample/Binaries/Linux/libEOSSDK-Linux-Shipping.so+0x192eee5) (BuildId: 96384c78bbd771b5)", @"==================" ];
1015 Объявляет — List<LogEvent> logEvents = Parse(lines);
1016 Вызывает Assert.AreEqual(4, logEvents[0].LineCount)
1017 Вызывает CheckEventGroup(logEvents, 0, 4, LogLevel.Warning, KnownLogEvents.Sanitizer_Thread)
1020 Объявляет — const int SummaryIndex = 2;
1021 Вызывает Assert.IsTrue(logEvents[SummaryIndex].Message.StartsWith("SUMMARY: ThreadSanitizer", StringComparison.Ordinal))
1022 Вызывает Assert.AreEqual("/mnt/horde/++Fortnite/Sync/Samples/Showcases/CitySample/Binaries/Linux/libEOSSDK-Linux-Shipping.so", logEvents[SummaryIndex].GetProperty("SummarySourceFile").ToString())
1023 Вызывает Assert.AreEqual("", logEvents[SummaryIndex].GetProperty("Symbol").ToString())
1024 Вызывает Assert.AreEqual("data race", logEvents[SummaryIndex].GetProperty("SummaryReason").ToString())
```

<a id="sym-14888"></a>

## ThreadSanitizerErrorMatcher_SummaryWithElaboratedSummaryReason

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1028 · method

```
ThreadSanitizerErrorMatcher_SummaryWithElaboratedSummaryReason()
```

AST · строки 1028–1050

```
1030 Объявляет — string[] lines = [ @"==================", @"WARNING: ThreadSanitizer: data race (pid=66092)", @"SUMMARY: ThreadSanitizer: lock-order-inversion (potential deadlock) /mnt/horde/++UE5/Sync/Engine/Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h:49:3 in UE::FPThreadsRecursiveMutex::Lock()", @"==================" ];
1038 Объявляет — List<LogEvent> logEvents = Parse(lines);
1039 Вызывает Assert.AreEqual(4, logEvents[0].LineCount)
1040 Вызывает CheckEventGroup(logEvents, 0, 4, LogLevel.Warning, KnownLogEvents.Sanitizer_Thread)
1043 Объявляет — const int SummaryIndex = 2;
1044 Вызывает Assert.IsTrue(logEvents[SummaryIndex].Message.StartsWith("SUMMARY: ThreadSanitizer", StringComparison.Ordinal))
1045 Вызывает Assert.AreEqual("/mnt/horde/++UE5/Sync/Engine/Source/Runtime/Core/Public/HAL/PThreadsRecursiveMutex.h", logEvents[SummaryIndex].GetProperty("SummarySourceFile").ToString())
1046 Вызывает Assert.AreEqual("49", logEvents[SummaryIndex].GetProperty("Line").ToString())
1047 Вызывает Assert.AreEqual("3", logEvents[SummaryIndex].GetProperty("Column").ToString())
1048 Вызывает Assert.AreEqual("UE::FPThreadsRecursiveMutex::Lock()", logEvents[SummaryIndex].GetProperty("Symbol").ToString())
1049 Вызывает Assert.AreEqual("lock-order-inversion (potential deadlock)", logEvents[SummaryIndex].GetProperty("SummaryReason").ToString())
```

<a id="sym-14889"></a>

## RaceDetectorSanitizerErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1053 · method

```
RaceDetectorSanitizerErrorMatcher()
```

AST · строки 1053–1110

```
1055 Объявляет — string[] lines = [ @"=========================================", @"WARNING: RaceDetector: data race detected", @"Read of size 8 at 00007506CACF3510 made at clock 103 by thread FAssetDataDiscovery (36672) which is now at clock 103:", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp (1648):     [Inline Frame] UE::AssetDataGather::Private::FAssetDataDiscovery::IsSynchronous() 0x00007FFD6F7501B7", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp (2272):     UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle() 0x00007FFD6F7501B7", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp (1969):     UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal() 0x00007FFD6F74A451", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp (1677):     UE::AssetDataGather::Private::FAssetDataDiscovery::Run() 0x00007FFD6F746CDB", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Private\Windows\WindowsRunnableThread.cpp (156):   FRunnableThreadWin::Run() 0x00007FFD8100B4A9", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Private\Windows\WindowsRunnableThread.cpp (79):    FRunnableThreadWin::GuardedRun() 0x00007FFD8100B2BB", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Private\Microsoft\MicrosoftRunnableThread.h (38):  FRunnableThreadWin::_ThreadProc() 0x00007FFD80FFF476", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Private\Sanitizer\RaceDetectorWindows.cpp (165):   InstrumentedStartThread() 0x00007FFD80D79704", @"Previous Write of size 8 at 00007506CACF3510 at clock 2768446 by thread GameThread (5288 alive) which is now at clock 2768848:", @"/build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp (1641):     [Inline Frame] UE::AssetDataGather::Private::FAssetDataDiscovery::StartAsync() 0x00007FFD6F7F096F", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp (3740):     UE::AssetDataGather::Private::FPreloader::DelayedInitialize() 0x00007FFD6F7F096F", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp (3695):     [Inline Frame] UE::AssetDataGather::Private::FPreloader::FPreloader::<lambda_1>::operator()() 0x00007FFD6F7F06C9", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Invoke.h (47):                    [Inline Frame] Invoke() 0x00007FFD6F7F06C9", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Function.h (292):                 UE::Core::Private::Function::TFunctionRefCaller<`lambda at .\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp:3695:73',void>::Call() 0x00007FFD6F7F06C9", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Function.h (414):                 [Inline Frame] UE::Core::Private::Function::TFunctionRefBase<UE::Core::Private::Function::TFunctionStorage<0>,void ()>::operator()() 0x00007FFD80BB9D1C", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Private\Misc\DelayedAutoRegister.cpp (26):         [Inline Frame] FDelayedAutoRegisterHelper::FDelayedAutoRegisterHelper::<lambda_18>::operator()() 0x00007FFD80BB9D1C", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Invoke.h (47):                    [Inline Frame] Invoke() 0x00007FFD80BB9D1C", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Function.h (292):                 UE::Core::Private::Function::TFunctionRefCaller<`lambda at .\Runtime\Core\Private\Misc\DelayedAutoRegister.cpp:26:3',void,EDelayedRegisterRunPhase>::Call() 0x00007FFD80BB9D1C", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Function.h (414):                 [Inline Frame] UE::Core::Private::Function::TFunctionRefBase<UE::Core::Private::Function::TFunctionStorage<0>,void (EDelayedRegisterRunPhase)>::operator()() 0x00007FFD80BBA88D", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Invoke.h (47):                    [Inline Frame] Invoke() 0x00007FFD80BBA88D", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Templates\Tuple.h (256):                    [Inline Frame] UE::Core::Private::Tuple::TTupleBase<TIntegerSequence<unsigned int> >::ApplyAfter() 0x00007FFD80BBA88D", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Delegates\DelegateInstancesImpl.h (805):    TBaseFunctorDelegateInstance<void (EDelayedRegisterRunPhase),FDefaultDelegateUserPolicy,TFunction<void (EDelayedRegisterRunPhase)> >::ExecuteIfSafe() 0x00007FFD80BBA88D", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Delegates\MulticastDelegateBase.h (286):    TMulticastDelegateBase<FDefaultDelegateUserPolicy>::Broadcast<IBaseDelegateInstance<void (EDelayedRegisterRunPhase),FDefaultDelegateUserPolicy>,EDelayedRegisterRunPhase>() 0x00007FFD80BBAA26", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Public\Delegates\DelegateSignatureImpl.inl (1134): [Inline Frame] TMulticastDelegate<void (EDelayedRegisterRunPhase),FDefaultDelegateUserPolicy>::Broadcast() 0x00007FFD80B272F4", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Core\Private\Misc\DelayedAutoRegister.cpp (64):         FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates() 0x00007FFD80B272F4", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\LaunchEngineLoop.cpp (6537):             FEngineLoop::AppInit() 0x00007FF6002ABB5C", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\LaunchEngineLoop.cpp (2752):             FEngineLoop::PreInitPreStartupScreen() 0x00007FF60029FA14", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\LaunchEngineLoop.cpp (4369):             [Inline Frame] FEngineLoop::PreInit() 0x00007FF600291DAB", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\Launch.cpp (40):                         [Inline Frame] EnginePreInit() 0x00007FF600291DAB", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\Launch.cpp (146):                        GuardedMain() 0x00007FF600291DAB", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\Windows\LaunchWindows.cpp (123):         GuardedMainWrapper() 0x00007FF6002C255B", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\Windows\LaunchWindows.cpp (277):         LaunchWindowsStartup() 0x00007FF6002C3046", @"D:\build\++Fortnite\Sync\Engine\Source\Runtime\Launch\Private\Windows\LaunchWindows.cpp (334):         WinMain() 0x00007FF6002C3272", @"D:\a\_work\1\s\src\vctools\crt\vcstartup\src\startup\exe_common.inl (102):                             [Inline Frame] invoke_main() 0x00007FF6002ECC72", @"D:\a\_work\1\s\src\vctools\crt\vcstartup\src\startup\exe_common.inl (288):                             __scrt_common_main_seh() 0x00007FF6002ECC72", @"C:\WINDOWS\System32\KERNEL32.DLL:                                                                      [Unknown Function] 0x00007FFDC87F4ED0", @"========================================" ];
1099 Объявляет — List<LogEvent> logEvents = Parse(lines);
1100 Вызывает Assert.AreEqual(40, logEvents[0].LineCount)
1101 Вызывает CheckEventGroup(logEvents, 0, 40, LogLevel.Warning, KnownLogEvents.Sanitizer_RaceDetector)
1103 Вызывает Assert.AreEqual(@"D:\build\++Fortnite\Sync\Engine\Source\Runtime\AssetRegistry\Private\AssetDataGatherer.cpp", logEvents[3].GetProperty("SourceFile").ToString())
1104 Вызывает Assert.AreEqual("1648", logEvents[3].GetProperty("Line").ToString())
1105 Вызывает Assert.AreEqual("[Inline Frame] UE::AssetDataGather::Private::FAssetDataDiscovery::IsSynchronous()", logEvents[3].GetProperty("Symbol").ToString())
1106 Вызывает Assert.AreEqual("data race detected", logEvents[1].GetProperty("SummaryReason").ToString())
1108 Вызывает Assert.AreEqual(@"C:\WINDOWS\System32\KERNEL32.DLL", logEvents[38].GetProperty("SourceFile").ToString())
1109 Вызывает Assert.AreEqual("[Unknown Function]", logEvents[38].GetProperty("Symbol").ToString())
```

<a id="sym-14890"></a>

## AddressSanitizerErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1113 · method

```
AddressSanitizerErrorMatcher()
```

AST · строки 1113–1181

```
1115 Объявляет — string[] lines = [ @"=================================================================", @"==30562==ERROR: AddressSanitizer: heap-use-after-free on address 0x617002aa8418 at pc 0x7f98a08bd090 bp 0x7ffc30203af0 sp 0x7ffc30203ae8", @"READ of size 8 at 0x617002aa8418 thread T0", @"    #0 0x7f98a08bd08f in UObjectBase::GetFName() const /mnt/horde/FNR+Main+Inc/Sync/Engine/Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h:166:10", @"", @"0x617002aa8418 is located 24 bytes inside of 712-byte region [0x617002aa8400,0x617002aa86c8)", @"freed by thread T0 here:", @"    #0 0x7f9a283e6b08 in __interceptor_free.part.5 /src/build/llvm-src/compiler-rt/lib/asan/asan_malloc_linux.cpp:52", @"", @"previously allocated by thread T0 here:", @"    #0 0x7f9a283e730d in posix_memalign /src/build/llvm-src/compiler-rt/lib/asan/asan_malloc_linux.cpp:145", @"", @"SUMMARY: AddressSanitizer: heap-use-after-free /mnt/horde/FNR+Main+Inc/Sync/Engine/Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h:166:10 in UObjectBase::GetFName() const", @"Shadow bytes around the buggy address:", @"  0x617002aa8180: 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00", @"  0x617002aa8200: 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00", @"  0x617002aa8280: 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00", @"  0x617002aa8300: 00 00 00 00 00 00 00 00 fa fa fa fa fa fa fa fa", @"  0x617002aa8380: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa", @"=>0x617002aa8400: fd fd fd[fd]fd fd fd fd fd fd fd fd fd fd fd fd", @"  0x617002aa8480: fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd", @"  0x617002aa8500: fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd", @"  0x617002aa8580: fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd", @"  0x617002aa8600: fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd fd", @"  0x617002aa8680: fd fd fd fd fd fd fd fd fd fa fa fa fa fa fa fa", @"Shadow byte legend (one shadow byte represents 8 application bytes):", @"  Addressable:           00", @"  Partially addressable: 01 02 03 04 05 06 07 ", @"  Heap left redzone:       fa", @"  Freed heap region:       fd", @"  Stack left redzone:      f1", @"  Stack mid redzone:       f2", @"  Stack right redzone:     f3", @"  Stack after return:      f5", @"  Stack use after scope:   f8", @"  Global redzone:          f9", @"  Global init order:       f6", @"  Poisoned by user:        f7", @"  Container overflow:      fc", @"  Array cookie:            ac", @"  Intra object redzone:    bb", @"  ASan internal:           fe", @"  Left alloca redzone:     ca", @"  Right alloca redzone:    cb", @"==30562==ABORTING", ];
1164 Объявляет — List<LogEvent> logEvents = Parse(lines);
1165 Вызывает Assert.AreEqual(45, logEvents[0].LineCount)
1166 Вызывает CheckEventGroup(logEvents, 0, 45, LogLevel.Error, KnownLogEvents.Sanitizer_Address)
1168 Объявляет — LogValue? column;
1169 Вызывает Assert.AreEqual("/src/build/llvm-src/compiler-rt/lib/asan/asan_malloc_linux.cpp", logEvents[7].GetProperty("SourceFile").ToString())
1170 Вызывает Assert.AreEqual("52", logEvents[7].GetProperty("Line").ToString())
1171 Вызывает Assert.IsFalse(logEvents[7].TryGetProperty("Column", out _))
1172 Вызывает Assert.AreEqual("__interceptor_free.part.5", logEvents[7].GetProperty("Symbol").ToString())
1175 Вызывает Assert.AreEqual("/mnt/horde/FNR+Main+Inc/Sync/Engine/Source/Runtime/CoreUObject/Public/UObject/UObjectBase.h", logEvents[12].GetProperty("SummarySourceFile").ToString())
1176 Вызывает Assert.AreEqual("166", logEvents[12].GetProperty("Line").ToString())
1177 Вызывает Assert.IsTrue(logEvents[12].TryGetProperty("Column", out column))
1178 Вызывает Assert.AreEqual("10", column.ToString())
1179 Вызывает Assert.AreEqual("UObjectBase::GetFName() const", logEvents[12].GetProperty("Symbol").ToString())
1180 Вызывает Assert.AreEqual("heap-use-after-free", logEvents[12].GetProperty("SummaryReason").ToString())
```

<a id="sym-14891"></a>

## AddressSanitizerErrorMatcher_SummaryWithEboot

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1184 · method

```
AddressSanitizerErrorMatcher_SummaryWithEboot()
```

AST · строки 1184–1381

```
1186 Объявляет — string[] lines = [ @"=================================================================", @"==85[0x18ca8]==ERROR: AddressSanitizer: use-after-poison on address 0x00d0572d5090 at pc 0x0000268d15d3 bp 0x0007effc1b90 sp 0x0007effc1b88", @"READ of size 2 at 0x00d0572d5090 thread T0", @"    #0 0x0000268d15d3  (eboot.bin+0x4c55d3)", @"    #1 0x0000268cb2ee  (eboot.bin+0x4bf2ee)", @"    #2 0x0000268d06b9  (eboot.bin+0x4c46b9)", @"    #3 0x0000268d072a  (eboot.bin+0x4c472a)", @"    #4 0x000026904cf7  (eboot.bin+0x4f8cf7)", @"    #5 0x0000268d2fd1  (eboot.bin+0x4c6fd1)", @"    #6 0x0000268d486c  (eboot.bin+0x4c886c)", @"    #7 0x0000268caf3e  (eboot.bin+0x4bef3e)", @"    #8 0x00002642a55f  (eboot.bin+0x1e55f)", @"    #9 0x00002642a2cd  (eboot.bin+0x1e2cd)", @"    #10 0x0000268ca9d9  (eboot.bin+0x4be9d9)", @"    #11 0x0000267c663d  (eboot.bin+0x3ba63d)", @"    #12 0x0000267433e9  (eboot.bin+0x3373e9)", @"    #13 0x00004005f913  (eboot.bin+0x19c53913)", @"    #14 0x00004005f7a1  (eboot.bin+0x19c537a1)", @"    #15 0x000036b55372  (eboot.bin+0x10749372)", @"    #16 0x000036bbc84e  (eboot.bin+0x107b084e)", @"    #17 0x00002a5e38ec  (eboot.bin+0x41d78ec)", @"    #18 0x000036b2bd70  (eboot.bin+0x1071fd70)", @"    #19 0x000036b2b1d9  (eboot.bin+0x1071f1d9)", @"    #20 0x000036bcd8e6  (eboot.bin+0x107c18e6)", @"    #21 0x000036bcd55b  (eboot.bin+0x107c155b)", @"    #22 0x000036b315a7  (eboot.bin+0x107255a7)", @"    #23 0x000036b32697  (eboot.bin+0x10726697)", @"    #24 0x000036b9dfde  (eboot.bin+0x10791fde)", @"    #25 0x000036bd751c  (eboot.bin+0x107cb51c)", @"    #26 0x000036bd72cb  (eboot.bin+0x107cb2cb)", @"    #27 0x0000265cc963  (eboot.bin+0x1c0963)", @"    #28 0x000031b40ed6  (eboot.bin+0xb734ed6)", @"    #29 0x000031ac8d2e  (eboot.bin+0xb6bcd2e)", @"    #30 0x000031b7c352  (eboot.bin+0xb770352)", @"    #31 0x000031b7bfa0  (eboot.bin+0xb76ffa0)", @"    #32 0x000029fdd12f  (eboot.bin+0x3bd112f)", @"    #33 0x000031a5885e  (eboot.bin+0xb64c85e)", @"    #34 0x00002a014420  (eboot.bin+0x3c08420)", @"    #35 0x00002a0140d5  (eboot.bin+0x3c080d5)", @"    #36 0x000029fdd12f  (eboot.bin+0x3bd112f)", @"    #37 0x000029fed56c  (eboot.bin+0x3be156c)", @"    #38 0x00002a014420  (eboot.bin+0x3c08420)", @"    #39 0x00002a0140d5  (eboot.bin+0x3c080d5)", @"    #40 0x000029fdd12f  (eboot.bin+0x3bd112f)", @"    #41 0x000029fc93f0  (eboot.bin+0x3bbd3f0)", @"    #42 0x000029fc902c  (eboot.bin+0x3bbd02c)", @"    #43 0x000029fe3f84  (eboot.bin+0x3bd7f84)", @"    #44 0x00002648e9c9  (eboot.bin+0x829c9)", @"    #45 0x000026541ad9  (eboot.bin+0x135ad9)", @"    #46 0x00002652a6bb  (eboot.bin+0x11e6bb)", @"    #47 0x00002653ea89  (eboot.bin+0x132a89)", @"    #48 0x00002652a6bb  (eboot.bin+0x11e6bb)", @"    #49 0x000030e67257  (eboot.bin+0xaa5b257)", @"    #50 0x000030e606e6  (eboot.bin+0xaa546e6)", @"    #51 0x000030e69fea  (eboot.bin+0xaa5dfea)", @"    #52 0x00002640c0bf  (eboot.bin+0xbf)", @"", @"Address 0x00d0572d5090 is a wild pointer inside of access range of size 0x000000000002.", @"SUMMARY: AddressSanitizer: use-after-poison (eboot.bin+0x4c55d3) at (eboot.bin+0x4c55d3)", @"Shadow bytes around the buggy address:", @"  0x00d0572d4e00: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d4e80: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d4f00: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d4f80: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5000: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"=>0x00d0572d5080: f7 f7[f7]f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5100: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5180: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5200: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5280: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5300: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"Shadow byte legend (one shadow byte represents 8 application bytes):", @"  Addressable:           00", @"  Partially addressable: 01 02 03 04 05 06 07 ", @"  Heap left redzone:       fa", @"  Freed heap region:       fd", @"  Stack left redzone:      f1", @"  Stack mid redzone:       f2", @"  Stack right redzone:     f3", @"  Stack after return:      f5", @"  Stack use after scope:   f8", @"  Global redzone:          f9", @"  Global init order:       f6", @"  Poisoned by user:        f7", @"  Container overflow:      fc", @"  Array cookie:            ac", @"  Intra object redzone:    bb", @"  ASan internal:           fe", @"  Left alloca redzone:     ca", @"  Right alloca redzone:    cb", @"Fatal error: [File:Z:/UEVFS/Root/Engine/Platforms/Source/Runtime/Core/Private/PlatformMemory.cpp] [Line: 520] ", @"ASan Error: =================================================================", @"==85[0x18ca8]==ERROR: AddressSanitizer: use-after-poison on address 0x00d0572d5090 at pc 0x0000268d15d3 bp 0x0007effc1b90 sp 0x0007effc1b88", @"READ of size 2 at 0x00d0572d5090 thread T0", @"    #0 0x0000268d15d3  (eboot.bin+0x4c55d3)", @"    #1 0x0000268cb2ee  (eboot.bin+0x4bf2ee)", @"    #2 0x0000268d06b9  (eboot.bin+0x4c46b9)", @"    #3 0x0000268d072a  (eboot.bin+0x4c472a)", @"    #4 0x000026904cf7  (eboot.bin+0x4f8cf7)", @"    #5 0x0000268d2fd1  (eboot.bin+0x4c6fd1)", @"    #6 0x0000268d486c  (eboot.bin+0x4c886c)", @"    #7 0x0000268caf3e  (eboot.bin+0x4bef3e)", @"    #8 0x00002642a55f  (eboot.bin+0x1e55f)", @"    #9 0x00002642a2cd  (eboot.bin+0x1e2cd)", @"    #10 0x0000268ca9d9  (eboot.bin+0x4be9d9)", @"    #11 0x0000267c663d  (eboot.bin+0x3ba63d)", @"    #12 0x0000267433e9  (eboot.bin+0x3373e9)", @"    #13 0x00004005f913  (eboot.bin+0x19c53913)", @"    #14 0x00004005f7a1  (eboot.bin+0x19c537a1)", @"    #15 0x000036b55372  (eboot.bin+0x10749372)", @"    #16 0x000036bbc84e  (eboot.bin+0x107b084e)", @"    #17 0x00002a5e38ec  (eboot.bin+0x41d78ec)", @"    #18 0x000036b2bd70  (eboot.bin+0x1071fd70)", @"    #19 0x000036b2b1d9  (eboot.bin+0x1071f1d9)", @"    #20 0x000036bcd8e6  (eboot.bin+0x107c18e6)", @"    #21 0x000036bcd55b  (eboot.bin+0x107c155b)", @"    #22 0x000036b315a7  (eboot.bin+0x107255a7)", @"    #23 0x000036b32697  (eboot.bin+0x10726697)", @"    #24 0x000036b9dfde  (eboot.bin+0x10791fde)", @"    #25 0x000036bd751c  (eboot.bin+0x107cb51c)", @"    #26 0x000036bd72cb  (eboot.bin+0x107cb2cb)", @"    #27 0x0000265cc963  (eboot.bin+0x1c0963)", @"    #28 0x000031b40ed6  (eboot.bin+0xb734ed6)", @"    #29 0x000031ac8d2e  (eboot.bin+0xb6bcd2e)", @"    #30 0x000031b7c352  (eboot.bin+0xb770352)", @"    #31 0x000031b7bfa0  (eboot.bin+0xb76ffa0)", @"    #32 0x000029fdd12f  (eboot.bin+0x3bd112f)", @"    #33 0x000031a5885e  (eboot.bin+0xb64c85e)", @"    #34 0x00002a014420  (eboot.bin+0x3c08420)", @"    #35 0x00002a0140d5  (eboot.bin+0x3c080d5)", @"    #36 0x000029fdd12f  (eboot.bin+0x3bd112f)", @"    #37 0x000029fed56c  (eboot.bin+0x3be156c)", @"    #38 0x00002a014420  (eboot.bin+0x3c08420)", @"    #39 0x00002a0140d5  (eboot.bin+0x3c080d5)", @"    #40 0x000029fdd12f  (eboot.bin+0x3bd112f)", @"    #41 0x000029fc93f0  (eboot.bin+0x3bbd3f0)", @"    #42 0x000029fc902c  (eboot.bin+0x3bbd02c)", @"    #43 0x000029fe3f84  (eboot.bin+0x3bd7f84)", @"    #44 0x00002648e9c9  (eboot.bin+0x829c9)", @"    #45 0x000026541ad9  (eboot.bin+0x135ad9)", @"    #46 0x00002652a6bb  (eboot.bin+0x11e6bb)", @"    #47 0x00002653ea89  (eboot.bin+0x132a89)", @"    #48 0x00002652a6bb  (eboot.bin+0x11e6bb)", @"    #49 0x000030e67257  (eboot.bin+0xaa5b257)", @"    #50 0x000030e606e6  (eboot.bin+0xaa546e6)", @"    #51 0x000030e69fea  (eboot.bin+0xaa5dfea)", @"    #52 0x00002640c0bf  (eboot.bin+0xbf)", @"", @"Address 0x00d0572d5090 is a wild pointer inside of access range of size 0x000000000002.", @"SUMMARY: AddressSanitizer: use-after-poison (eboot.bin+0x4c55d3) at (eboot.bin+0x4c55d3)", @"Shadow bytes around the buggy address:", @"  0x00d0572d4e00: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d4e80: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d4f00: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d4f80: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5000: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"=>0x00d0572d5080: f7 f7[f7]f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5100: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5180: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5200: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5280: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"  0x00d0572d5300: f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7 f7", @"Shadow byte legend (one shadow byte represents 8 application bytes):", @"  Addressable:           00", @"  Partially addressable: 01 02 03 04 05 06 07 ", @"  Heap left redzone:       fa", @"  Freed heap region:       fd", @"  Stack left redzone:      f1", @"  Stack mid redzone:       f2", @"  Stack right redzone:     f3", @"  Stack after return:      f5", @"  Stack use after scope:   f8", @"  Global redzone:          f9", @"  Global init order:       f6", @"  Poisoned by user:        f7", @"  Container overflow:      fc", @"  Array cookie:            ac", @"  Intra object redzone:    bb", @"  ASan internal:           fe", @"  Left alloca redzone:     ca", @"  Right alloca redzone:    cb", @"", @"End of Address Sanitizer report", ];
1373 Объявляет — List<LogEvent> logEvents = Parse(lines);
1374 Вызывает Assert.AreEqual(183, logEvents[0].LineCount)
1375 Вызывает CheckEventGroup(logEvents, 0, 183, LogLevel.Error, KnownLogEvents.Sanitizer_Address)
1378 Вызывает Assert.AreEqual("eboot.bin", logEvents[58].GetProperty("SummarySourceFile").ToString())
1379 Вызывает Assert.AreEqual("eboot.bin+0x4c55d3", logEvents[58].GetProperty("Symbol").ToString())
1380 Вызывает Assert.AreEqual("use-after-poison", logEvents[58].GetProperty("SummaryReason").ToString())
```

<a id="sym-14892"></a>

## LocalizationChannelMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1384 · method

```
LocalizationChannelMatcher()
```

AST · строки 1384–1422

```
1386 Объявляет — string[] lines = [ @"[2022.05.31-04.25.40:235][  0]LogGatherTextFromSourceCommandlet: Warning: Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp(3717): LOCTEXT macro has an empty identifier and cannot be gathered.", @"[2022.06.01-04.29.09:630][  0]LogLocTextHelper: Warning: Plugins/Experimental/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp(39): Text conflict from UI_COMMAND macro for namespace ""UICommands.FUVEditorCommands"" and key ""SplitAction_ToolTip"". The conflicting sources are ""Given an edge selection, split those edges. Given a vertex selection, split any selected bowtie vertices. Given a triangle selection, split along selection boundaries."" and ""Given an edge selection, split those edges. Given a vertex selection, split any selected bowtie vertices."".", @"[2022.06.01-04.29.09:630][  0]LogLocTextHelper: Warning: Content/Localization/Engine/Engine.manifest: See conflicting location.", ];
1394 Объявляет — List<LogEvent> logEvents = Parse(lines);
1395 Вызывает Assert.AreEqual(3, logEvents.Count)
1396 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Warning, KnownLogEvents.Engine_Localization)
1397 Вызывает CheckEventGroup(logEvents.Slice(1, 2), 1, 2, LogLevel.Warning, KnownLogEvents.Engine_Localization)
1399 Объявляет — LogEvent logEvent = logEvents[0];
1400 Вызывает Assert.AreEqual("LogGatherTextFromSourceCommandlet", logEvent.GetProperty("channel").ToString())
1401 Вызывает Assert.AreEqual("Warning", logEvent.GetProperty("severity").ToString())
1402 Вызывает Assert.AreEqual("Engine/Plugins/Enterprise/VariantManager/Source/VariantManager/Private/SVariantManager.cpp", logEvent.GetProperty<LogValue>("file")!.Properties![LogEventPropertyName.RelativePath]?.ToString())
1403 Вызывает Assert.AreEqual("3717", logEvent.GetProperty("line").ToString())
1404 Вызывает Assert.AreEqual(0, logEvent.LineIndex)
1405 Вызывает Assert.AreEqual(1, logEvent.LineCount)
1407 Записывает в logEvent значение logEvents[1]
1408 Вызывает Assert.AreEqual("LogLocTextHelper", logEvent.GetProperty("channel").ToString())
1409 Вызывает Assert.AreEqual("Warning", logEvent.GetProperty("severity").ToString())
1410 Вызывает Assert.AreEqual("Engine/Plugins/Experimental/UVEditor/Source/UVEditor/Private/UVEditorCommands.cpp", logEvent.GetProperty<LogValue>("file")!.Properties![LogEventPropertyName.RelativePath]?.ToString())
1411 Вызывает Assert.AreEqual("39", logEvent.GetProperty("line").ToString())
1412 Вызывает Assert.AreEqual(0, logEvent.LineIndex)
1413 Вызывает Assert.AreEqual(2, logEvent.LineCount)
1415 Записывает в logEvent значение logEvents[2]
1416 Вызывает Assert.AreEqual("LogLocTextHelper", logEvent.GetProperty("channel").ToString())
1417 Вызывает Assert.AreEqual("Warning", logEvent.GetProperty("severity").ToString())
1418 Вызывает Assert.AreEqual("Engine/Content/Localization/Engine/Engine.manifest", logEvent.GetProperty<LogValue>("file")!.Properties![LogEventPropertyName.RelativePath]?.ToString())
1419 Вызывает Assert.AreEqual(1, logEvent.LineIndex)
1420 Вызывает Assert.AreEqual(2, logEvent.LineCount)
```

<a id="sym-14893"></a>

## HangingIndentMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1425 · method

```
HangingIndentMatcher()
```

AST · строки 1425–1459

```
1427 Объявляет — string[] lines = [ @"first line", @"first line in multi-line message", @"  this is a hanging indent", @"   this is also hanging", @"this is a separate item", ];
1436 Объявляет — LogBuffer buffer = new(10);
1437 Вызывает buffer.AddLines(lines)
1439 Вызывает Assert.IsTrue(buffer.IsAligned(0, buffer.CurrentLine))
1440 Вызывает Assert.IsTrue(buffer.IsAligned(1, buffer.CurrentLine))
1441 Вызывает Assert.IsTrue(buffer.IsAligned(2, buffer.CurrentLine))
1442 Вызывает Assert.IsTrue(buffer.IsAligned(3, buffer.CurrentLine))
1443 Вызывает Assert.IsTrue(buffer.IsAligned(4, buffer.CurrentLine))
1444 Вызывает Assert.IsFalse(buffer.IsAligned(5, buffer.CurrentLine))
1446 Объявляет — string? firstIndentedLine = buffer[2];
1447 Вызывает Assert.IsTrue(buffer.IsAligned(2, firstIndentedLine))
1448 Вызывает Assert.IsTrue(buffer.IsAligned(3, firstIndentedLine))
1449 Вызывает Assert.IsFalse(buffer.IsAligned(4, firstIndentedLine))
1451 Вызывает Assert.IsFalse(buffer.IsHanging(1, buffer.CurrentLine))
1452 Вызывает Assert.IsTrue(buffer.IsHanging(2, buffer.CurrentLine))
1453 Вызывает Assert.IsTrue(buffer.IsHanging(3, buffer.CurrentLine))
1454 Вызывает Assert.IsFalse(buffer.IsHanging(4, buffer.CurrentLine))
1456 Вызывает Assert.IsFalse(buffer.IsHanging(2, firstIndentedLine))
1457 Вызывает Assert.IsTrue(buffer.IsHanging(3, firstIndentedLine))
1458 Вызывает Assert.IsFalse(buffer.IsHanging(4, firstIndentedLine))
```

<a id="sym-14894"></a>

## MsTestEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1462 · method

```
MsTestEventMatcher()
```

AST · строки 1462–1492

```
1464 Объявляет — string[] lines = [ @"Microsoft (R) Test Execution Command Line Tool Version 17.2.0 (x64)", @"Copyright (c) Microsoft Corporation.  All rights reserved.", @"Starting test execution, please wait...", @"A total of 1 test files matched the specified pattern.", @"", @"  Failed ExplicitGroupingTest [219 ms]", @"  Error Message:", @"   Assert.AreEqual failed. Expected:<2>. Actual:<1>.", @"  Stack Trace:", @"     at Horde.Build.Tests.IssueServiceTests.ExplicitGroupingTest() in /app/Source/Programs/Horde/Horde.Build.Tests/IssueServiceTests.cs:line 1382", @"   at Microsoft.VisualStudio.TestPlatform.MSTestAdapter.PlatformServices.ThreadOperations.ExecuteWithAbortSafety(Action action)", @"", @"  Standard Output Messages:", @" info: Horde.Build.Issues.IssueService[0]", @"       Updating issues for 62a21de84f3b4344e94f3f10:0000:0004", @" info: Horde.Build.Logs.LogEventCollection[0]", @"       Querying for log events for log 62a21de84f3b4344e94f3f15 creation time 06/09/2022 16:20:56", @" info: Horde.Build.Auditing.AuditLog[0]", @"       Created issue 1", @" info: Horde.Build.Auditing.AuditLog[0]", @"       Changed severity to Error", ];
1489 Объявляет — List<LogEvent> logEvents = Parse(lines);
1490 Вызывает Assert.AreEqual(6, logEvents.Count)
1491 Вызывает CheckEventGroup(logEvents, 5, 6, LogLevel.Error, KnownLogEvents.MSTest)
```

<a id="sym-14895"></a>

## MsTestEventMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1495 · method

```
MsTestEventMatcher2()
```

AST · строки 1495–1511

```
1497 Объявляет — string[] lines = [ @"  Passed ConditionSimple [154 ms]", @"  Passed GetPoolQueueSizes [1 s]", @"  Failed DowntimeActive [6 s]", @"  Error Message:", @"   Assert.AreEqual failed. Expected:<1>. Actual:<0>.", @"  Stack Trace:", @"     at Horde.Server.Tests.Fleet.JobQueueStrategyTest.DowntimeActive() in /app/Source/Programs/Horde/Horde.Server.Tests/Fleet/JobQueueStrategyTest.cs:line 40", ];
1508 Объявляет — List<LogEvent> logEvents = Parse(lines);
1509 Вызывает Assert.AreEqual(5, logEvents.Count)
1510 Вызывает CheckEventGroup(logEvents, 2, 5, LogLevel.Error, KnownLogEvents.MSTest)
```

<a id="sym-14896"></a>

## MsTestEventMatcher3

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1514 · method

```
MsTestEventMatcher3()
```

AST · строки 1514–1531

```
1516 Объявляет — string[] lines = [ @" info: Horde.Server.Auditing.AuditLog[0]", @"       Session 662a561ef41fb04ceda48319 started", @"", @"  Failed AutoConformAgentsAsync (True,200,) [208 ms]", @"  Error Message:", @"   Assert.AreEqual failed. Expected:<True>. Actual:<False>.", @"  Stack Trace:", @"     at Horde.Server.Tests.Agents.Pools.PoolUpdateServiceTest.AutoConformAgentsAsync(Boolean conformRequested, Nullable`1[] autoConformThresholdsM) in /app/Source/Programs/Horde/Horde.Server.Tests/Agents/Pools/PoolUpdateServiceTest.cs:line 120", ];
1528 Объявляет — List<LogEvent> logEvents = Parse(lines);
1529 Вызывает Assert.AreEqual(5, logEvents.Count)
1530 Вызывает CheckEventGroup(logEvents, 3, 5, LogLevel.Error, KnownLogEvents.MSTest)
```

<a id="sym-14897"></a>

## ZenCliEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1534 · method

```
ZenCliEventMatcher()
```

AST · строки 1534–1585

```
1536 Объявляет — string[] lines = [ @"[2025-03-14 09:17:37.209] [warning] HttpClient request failed (session: 07e58d18351114f0452d7a10): Url: http://use-corp.jupiter.devtools.epicgames.com:8080/api/v2/builds/fortnite.oplog/FortniteGame.staged-build.fortnite-main.Windows-Server/07e58d18f6299c5324851bb7/blobs/255310fd5b5048ba3e4a7a7e64d97b8756037419, Status: 504, Bytes: 1807567166/19 (Up/Down), Elapsed: 109.533087s, Reponse: '{""error_code"": 504}', Reason: 'Gateway Time-out'", @"[2025-03-14 09:17:37.209] [info] Retry: HTTP error 504 Gateway Timeout ({""error_code"": 504}) Attempt 2/3", @"Uploading blobs   47% (5m20s): Compressed 15/15 (45.4G/45.4G) chunks. Uploaded 250/254 (25.3G/52.9G) blobs (12.0G 0bits/s)", @"Uploading blobs   47% (5m25s): Compressed 15/15 (45.4G/45.4G) chunks. Uploaded 250/254 (25.3G/52.9G) blobs (12.0G 0bits/s)", @"[2025-03-14 09:18:42.123] [warning] HttpClient request failed (session: 07e58d18351114f0452d7a10): Url: http://use-corp.jupiter.devtools.epicgames.com:8080/api/v2/builds/fortnite.oplog/FortniteGame.staged-build.fortnite-main.Windows-Server/07e58d18f6299c5324851bb7/blobs/808890007cea205213cd3b41768601baa8e7b7ec, Status: 504, Bytes: 1522307998/19 (Up/Down), Elapsed: 88.734826s, Reponse: '{""error_code"": 504}', Reason: 'Gateway Time-out'", @"Uploading blobs   47% (5m30s): Compressed 15/15 (45.4G/45.4G) chunks. Uploaded 250/254 (25.3G/52.9G) blobs (12.0G 0bits/s)", @"Uploading blobs   47% (5m35s): Compressed 15/15 (45.4G/45.4G) chunks. Uploaded 250/254 (25.3G/52.9G) blobs (12.0G 0bits/s)", @"Uploading blobs   47% (5m40s): Compressed 15/15 (45.4G/45.4G) chunks. Uploaded 250/254 (25.3G/52.9G) blobs (12.0G 0bits/s)", @"[2025-03-14 09:18:58.492] [warning] HttpClient request failed (session: 07e58d18351114f0452d7a10): Url: http://use-corp.jupiter.devtools.epicgames.com:8080/api/v2/builds/fortnite.oplog/FortniteGame.staged-build.fortnite-main.Windows-Server/07e58d18f6299c5324851bb7/blobs/c4fd36d11b830735f28cbe23096eb7c79f030cad, Status: 504, Bytes: 1523839912/19 (Up/Down), Elapsed: 102.125895s, Reponse: '{""error_code"": 504}', Reason: 'Gateway Time-out'", @"[2025-03-14 09:19:00.902] [warning] HttpClient request failed (session: 07e58d18351114f0452d7a10): Url: http://use-corp.jupiter.devtools.epicgames.com:8080/api/v2/builds/fortnite.oplog/FortniteGame.staged-build.fortnite-main.Windows-Server/07e58d18f6299c5324851bb7/blobs/6a12b6c4dfaf7eeafe0259fde410c4b25bb3be64, Status: 504, Bytes: 1522162526/19 (Up/Down), Elapsed: 104.317546s, Reponse: '{""error_code"": 504}', Reason: 'Gateway Time-out'", @"Uploading blobs   47% (5m45s): Compressed 15/15 (45.4G/45.4G) chunks. Uploaded 250/254 (25.3G/52.9G) blobs (12.0G 0bits/s)", @"Uploading blobs   47% (6m00s): Compressed 15/15 (45.4G/45.4G) chunks. Uploaded 250/254 (25.3G/52.9G) blobs (12.0G 0bits/s)", "[00:03:13.217] [warning] HttpClient request failed (session: 0900d2e1756b2902977dcb54): Url: https://jupiter.devtools.epicgames.com/api/v2/builds/ue.oplog/UE.installed-build.ue5-main.Windows/0900d2e1fbe05d9d083c8de7/blobs/b0b64bfd6d096164927606b5d0f945bc2193c6ad, Status: 504, Error: '' (0), Bytes: 1572747/132 (Up/Down), Elapsed: 1m00s, Response: '<html>" , "                         <head><title>504 Gateway Time-out</title></head>" , "                         <body>" , "                         <center><h1>504 Gateway Time-out</h1></center>" , "                         </body>" , "                         </html>" , "                         ', Reason: 'Gateway Time-out'" , "[00:03:13.217] [info] Retry: HTTP error 504 Gateway Timeout (<html>" , "                      <head><title>504 Gateway Time-out</title></head>", "                      <body>" , "                      <center><h1>504 Gateway Time-out</h1></center>" , "                      </body>" , "                      </html>" , "                      ) Attempt 1/3" , @"[2025-03-14 09:19:20.663] [warning] HttpClient request failed (session: 07e58d18351114f0452d7a10): Url: http://use-corp.jupiter.devtools.epicgames.com:8080/api/v2/builds/fortnite.oplog/FortniteGame.staged-build.fortnite-main.Windows-Server/07e58d18f6299c5324851bb7/blobs/255310fd5b5048ba3e4a7a7e64d97b8756037419, Status: 504, Bytes: 1807567166/19 (Up/Down), Elapsed: 103.452505s, Reponse: '{""error_code"": 504}', Reason: 'Gateway Time-out'", @"Generated 0 (0B 0B/s) and uploaded 239 (7.46G) blocks. Compressed 15 (10.5G 0B/s) and uploaded 11 (4.59G) chunks. Transferred 12.1G (0bits/s) in 6m05s", @"[2025-03-14 09:19:23.225] [error] [builds_cmd.cpp:6643] Multiple errors:", @"    Failed putting build part: JupiterSession::PutBuildBlob: HTTP error 504 Gateway Timeout ({""error_code"": 504}) (504)", @"    Failed putting build part: JupiterSession::PutBuildBlob: HTTP error 504 Gateway Timeout ({""error_code"": 504}) (504)", @"    Failed putting build part: JupiterSession::PutBuildBlob: HTTP error 504 Gateway Timeout ({""error_code"": 504}) (504)", @"    Failed putting build part: JupiterSession::PutBuildBlob: HTTP error 504 Gateway Timeout ({""error_code"": 504}) (504)", @"Error: Operation failed due to a http error: Failed putting build part: JupiterSession::PutBuildBlob: HTTP error 504 Gateway Timeout ({""error_code"": 504}) (504)" ];
1574 Объявляет — List<LogEvent> logEvents = Parse(lines);
1577 Вызывает Assert.AreEqual(7, logEvents.Count)
1584 Вызывает CheckEventGroup(logEvents.Slice(logEvents.Count - 1, 1), 33, 1, LogLevel.Information, KnownLogEvents.ZenCli_Event)
```

<a id="sym-14898"></a>

## Parse

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1587 · method

```
Parse(IEnumerable<string> lines)
```

AST · строки 1587–1590

```
1589 Возвращает Parse(String.Join("\n", lines))
```

<a id="sym-14899"></a>

## Parse

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1592 · method

```
Parse(string text)
```

AST · строки 1592–1595

```
1594 Возвращает Parse(text, s_rootDir)
```

<a id="sym-14900"></a>

## Parse

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1597 · method

```
Parse(string text, DirectoryReference workspaceDir)
```

AST · строки 1597–1622

```
1599 Объявляет — byte[] textBytes = Encoding.UTF8.GetBytes(text);
1601 Объявляет — Random generator = new(0);
1603 Объявляет — LoggerCapture logger = new();
1605 Объявляет — PerforceMetadataLogger perforceLogger = new(logger);
1606 Вызывает perforceLogger.AddClientView(workspaceDir, "//UE4/Main/...", 12345)
1608 Область использования — using (LogEventParser parser = new(perforceLogger))
1610   Вызывает parser.AddMatchers(LogMatcherCollections.AutomationUtilsMatchers)
1611   Вызывает parser.AddMatchers(LogMatcherCollections.UBTMatchers)
1613   Объявляет — int pos = 0;
1614   Цикл с условием — while (pos < textBytes.Length)
1616     Объявляет — int len = Math.Min((int)(generator.NextDouble() * 256), textBytes.Length - pos);
1617     Вызывает parser.WriteData(textBytes.AsMemory(pos, len))
1618     Обновляет pos операцией += с len
1621 Возвращает logger._events
```

<a id="sym-14901"></a>

## CheckEventGroup

Source/Programs/Shared/EpicGames.LogMatchers.Tests/AutomationToolLogEventParserTests.cs, строка 1624 · method

```
CheckEventGroup(IEnumerable<LogEvent> logEvents, int index, int count, LogLevel level, EventId eventId = default, bool isComplete = true)
```

AST · строки 1624–1646

```
1626 Объявляет — IEnumerator<LogEvent> enumerator = logEvents.GetEnumerator();
1627 Цикл — for (int idx = 0; idx < count; idx++)
1629   Вызывает Assert.IsTrue(enumerator.MoveNext())
1631   Объявляет — LogEvent logEvent = enumerator.Current;
1632   Вызывает Assert.AreEqual(level, logEvent.Level, "Log level mismatch")
1633   Вызывает Assert.AreEqual(eventId, logEvent.Id, "Event ID mismatch")
1634   Вызывает Assert.AreEqual(idx, logEvent.LineIndex, "Line index mismatch")
1635   Если isComplete || idx + 1 == count
1637     Вызывает Assert.AreEqual(count, logEvent.LineCount, "Line count mismatch")
1640   Иначе
1641     Вызывает Assert.IsLessThanOrEqualTo(count, logEvent.LineCount, "Line count is greater than it should be")
1643   Вызывает Assert.AreEqual(index + idx, logEvent.GetProperty(LogLine))
1645 Вызывает Assert.IsFalse(enumerator.MoveNext())
```

<a id="sym-14902"></a>

## Dispose

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 22 · method

```
Dispose()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-14903"></a>

## Reset

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 27 · method

```
Reset()
```

AST · строки 27–31

```
29 Вызывает _events.Clear()
30 Записывает в _logLineIndex значение 0
```

<a id="sym-14904"></a>

## Log

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 39 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 39–50

```
41 Объявляет — LogEvent logEvent = LogEvent.Read(JsonLogEvent.FromLoggerState(logLevel, eventId, state, exception, formatter).Data.Span);
42 Если logEvent.Level != LogLevel.Information || logEvent.Id != default || logEvent.Properties != null
44   Объявляет — KeyValuePair<string, object?>[] items = [new KeyValuePair<string, object?>(LogLine, _logLineIndex)];
45   Записывает в logEvent.Properties значение (logEvent.Properties == null) ? items : Enumerable.Concat(logEvent.Properties, items)
46   Вызывает _events.Add(logEvent)
49 Операция — _logLineIndex++
```

<a id="sym-14905"></a>

## CompileEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 54 · method

```
CompileEventMatcher()
```

AST · строки 54–91

```
58 Объявляет — string[] lines = [ @"  C:\Horde/Fortnite Game/Source/FortniteGame/Private/FortVehicleManager.cpp(78): error C2664: 'FDelegateHandle TBaseMulticastDelegate&lt;void,FChaosScene *&gt;::AddUObject&lt;AFortVehicleManager,&gt;(const UserClass *,void (__cdecl AFortVehicleManager::* )(FChaosScene *) const)': cannot convert argument 2 from 'void (__cdecl AFortVehicleManager::* )(FPhysScene *)' to 'void (__cdecl AFortVehicleManager::* )(FChaosScene *)'", @"          with", @"          [", @"              UserClass=AFortVehicleManager", @"          ]", @"  C:\Horde/Fortnite Game/Source/FortniteGame/Private/FortVehicleManager.cpp(78): note: Types pointed to are unrelated; conversion requires reinterpret_cast, C-style cast or function-style cast", @"  C:\Horde\Sync\Engine\Source\Runtime\Core\Public\Delegates/DelegateSignatureImpl.inl(871): note: see declaration of 'TBaseMulticastDelegate&lt;void,FChaosScene *&gt;::AddUObject'", @"", @"Error executing d:\build\AutoSDK\Sync\HostWin64\Win64\VS2019\14.29.30145\bin\HostX64\x64\cl.exe (tool returned code: 2)", ];
71 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
72 Вызывает CheckEventGroup(logEvents, 0, 7, LogLevel.Error, KnownLogEvents.Compiler)
74 Вызывает Assert.AreEqual("C2664", logEvents[0].GetProperty("code").ToString())
75 Вызывает Assert.AreEqual("78", logEvents[0].GetProperty("line").ToString())
77 Объявляет — LogValue fileProperty = (LogValue)logEvents[0].GetProperty("file");
78 Вызывает Assert.AreEqual(@"C:\Horde/Fortnite Game/Source/FortniteGame/Private/FortVehicleManager.cpp", fileProperty.Text)
79 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
81 Объявляет — LogValue noteProperty1 = logEvents[5].GetProperty<LogValue>("file");
82 Вызывает Assert.AreEqual(@"C:\Horde/Fortnite Game/Source/FortniteGame/Private/FortVehicleManager.cpp", noteProperty1.Text)
83 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty1.Type)
85 Объявляет — LogValue noteProperty2 = logEvents[6].GetProperty<LogValue>("file");
86 Вызывает Assert.AreEqual(@"C:\Horde\Sync\Engine\Source\Runtime\Core\Public\Delegates/DelegateSignatureImpl.inl", noteProperty2.Text)
```

<a id="sym-14906"></a>

## CompileHppEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 94 · method

```
CompileHppEventMatcher()
```

AST · строки 94–108

```
98 Объявляет — string[] lines = [ @"D:/build/U5M+Inc/Sync/Engine/Source/ThirdParty/nanoflann/1.4.2/include\nanoflann/nanoflann.hpp(129,9): error: cannot use 'throw' with exceptions disabled", @"        throw std::logic_error(""Try to change the size of a std::array."");", @"        ^", ];
105 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
106 Вызывает CheckEventGroup(logEvents, 0, 3, LogLevel.Error, KnownLogEvents.Compiler)
```

<a id="sym-14907"></a>

## MicrosoftEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 111 · method

```
MicrosoftEventMatcher()
```

AST · строки 111–149

```
115 Объявляет — string[] lines = [ @" C:\Horde\Foo\Bar.txt(20): warning TL2012: Some error message", @" C:\Horde\Foo\Bar.txt(20, 30) : warning TL2034: Some error message", @" CSC : error CS2012: Cannot open 'D:\Build\++UE4\Sync\Engine\Source\Programs\Enterprise\Datasmith\DatasmithRevitExporter\Resources\obj\Release\DatasmithRevitResources.dll' for writing -- 'The process cannot access the file 'D:\Build\++UE4\Sync\Engine\Source\Programs\Enterprise\Datasmith\DatasmithRevitExporter\Resources\obj\Release\DatasmithRevitResources.dll' because it is being used by another process.' [D:\Build\++UE4\Sync\Engine\Source\Programs\Enterprise\Datasmith\DatasmithRevitExporter\Resources\DatasmithRevitResources.csproj]" ];
122 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
123 Вызывает Assert.AreEqual(3, logEvents.Count)
126 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Warning, KnownLogEvents.Microsoft)
127 Вызывает Assert.AreEqual("TL2012", logEvents[0].GetProperty("code").ToString())
128 Вызывает Assert.AreEqual("20", logEvents[0].GetProperty("line").ToString())
130 Объявляет — LogValue fileProperty0 = (LogValue)logEvents[0].GetProperty("file");
131 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty0.Type)
132 Вызывает Assert.AreEqual(@"C:\Horde\Foo\Bar.txt", fileProperty0.Text)
135 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 1, 1, LogLevel.Warning, KnownLogEvents.Microsoft)
136 Вызывает Assert.AreEqual("TL2034", logEvents[1].GetProperty("code").ToString())
137 Вызывает Assert.AreEqual("20", logEvents[1].GetProperty("line").ToString())
138 Вызывает Assert.AreEqual("30", logEvents[1].GetProperty("column").ToString())
140 Объявляет — LogValue fileProperty1 = logEvents[1].GetProperty<LogValue>("file");
141 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty1.Type)
142 Вызывает Assert.AreEqual(@"C:\Horde\Foo\Bar.txt", fileProperty1.Text)
145 Вызывает CheckEventGroup(logEvents.Slice(2, 1), 2, 1, LogLevel.Error, KnownLogEvents.Microsoft)
146 Вызывает Assert.AreEqual("CS2012", logEvents[2].GetProperty("code").ToString())
147 Вызывает Assert.AreEqual("CSC", logEvents[2].GetProperty("tool").ToString())
```

<a id="sym-14908"></a>

## WarningsAsErrorsEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 152 · method

```
WarningsAsErrorsEventMatcher()
```

AST · строки 152–184

```
156 Объявляет — string[] lines = [ @"C:\Horde\Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp(249): error C2220: the following warning is treated as an error", @"C:\Horde\Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp(249): warning C4996: 'UEditorLevelLibrary::PilotLevelActor': The Editor Scripting Utilities Plugin is deprecated - Use the function in Level Editor Subsystem Please update your code to the new API before upgrading to the next release, otherwise your project will no longer compile.", @"..\Plugins\Editor\EditorScriptingUtilities\Source\EditorScriptingUtilities\Public\EditorLevelLibrary.h(122): note: see declaration of 'UEditorLevelLibrary::PilotLevelActor'", @"C:\Horde\Engine\Plugins\Experimental\VirtualCamera\Source\VirtualCamera\Private\VCamBlueprintFunctionLibrary.cpp(314): warning C4996: 'UEditorLevelLibrary::EditorSetGameView': The Editor Scripting Utilities Plugin is deprecated - Use the function in Level Editor Subsystem Please update your code to the new API before upgrading to the next release, otherwise your project will no longer compile.", @"..\Plugins\Editor\EditorScriptingUtilities\Source\EditorScriptingUtilities\Public\EditorLevelLibrary.h(190): note: see declaration of 'UEditorLevelLibrary::EditorSetGameView'" ];
165 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
166 Вызывает Assert.AreEqual(5, logEvents.Count)
167 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Error, KnownLogEvents.Compiler)
168 Вызывает CheckEventGroup(logEvents.Slice(1, 2), 1, 2, LogLevel.Error, KnownLogEvents.Compiler)
169 Вызывает CheckEventGroup(logEvents.Slice(3, 2), 3, 2, LogLevel.Error, KnownLogEvents.Compiler)
171 Объявляет — LogEvent logEvent = logEvents[1];
172 Вызывает Assert.AreEqual("C4996", logEvent.GetProperty("code").ToString())
173 Вызывает Assert.AreEqual(LogLevel.Error, logEvent.Level)
180 Объявляет — LogValue noteProperty1 = logEvents[2].GetProperty<LogValue>("file");
181 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty1.Type)
182 Вызывает Assert.AreEqual(@"Engine\Plugins\Editor\EditorScriptingUtilities\Source\EditorScriptingUtilities\Public\EditorLevelLibrary.h", noteProperty1.Properties![LogEventPropertyName.File]?.ToString()!)
```

<a id="sym-14909"></a>

## ClangEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 187 · method

```
ClangEventMatcher()
```

AST · строки 187–201

```
189 Объявляет — string[] lines = [ @"  In file included from D:\\build\\++Fortnite+Dev+Build+AWS+Incremental\\Sync\\FortniteGame\\Intermediate\\Build\\PS5\\FortniteClient\\Development\\FortInstallBundleManager\\Module.FortInstallBundleManager.cpp:3:", @"  In file included from D:\\build\\++Fortnite+Dev+Build+AWS+Incremental\\Sync\\FortniteGame\\Intermediate\\Build\\PS5\\FortniteClient\\Development\\FortInstallBundleManager\\Module.FortInstallBundleManager.cpp:3:", @"  D:/build/++Fortnite+Dev+Build+AWS+Incremental/Sync/FortniteGame/Plugins/Runtime/FortInstallBundleManager/Source/Private/FortInstallBundleManagerUtil.cpp(38,11): fatal error: 'PlatformInstallBundleSource.h' file not found", @"          #include ""PlatformInstallBundleSource.h""", @"                   ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"  1 error generated." ];
199 Объявляет — List<LogEvent> events = Parse(String.Join("\n", lines));
200 Вызывает CheckEventGroup(events, 0, 5, LogLevel.Error, KnownLogEvents.Compiler)
```

<a id="sym-14910"></a>

## ClangEventMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 204 · method

```
ClangEventMatcher2()
```

AST · строки 204–236

```
207 Объявляет — string[] lines = [ @"[1/7] Compile NaniteMeshLodGroupUpdateCommandlet.cpp", @"[2/7] Compile NaniteMeshLodGroupUpdateCommandlet.cpp", @"/mnt/horde/U5+RES+Inc+Min/Sync/Samples/Showcases/CitySample/Source/CitySampleEditor/Commandlets/NaniteMeshLodGroupUpdateCommandlet.cpp:33:9: error: 'ClassNames' is deprecated: Class names are now represented by path names. Please use ClassPaths. Please update your code to the new API before upgrading to the next release, otherwise your project will no longer compile. [-Werror,-Wdeprecated-declarations]", @"        Filter.ClassNames.Add(FName(TEXT(""StaticMesh""))); ", @"               ^", @"/mnt/horde/U5+RES+Inc+Min/Sync/Engine/Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h:35:2: note: 'ClassNames' has been explicitly marked deprecated here", @"        UE_DEPRECATED(5.1, ""Class names are now represented by path names. Please use ClassPaths."")", @"        ^", @"/mnt/horde/U5+RES+Inc+Min/Sync/Engine/Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:232:43: note: expanded from macro 'UE_DEPRECATED'", @"#define UE_DEPRECATED(Version, Message) [[deprecated(Message "" Please update your code to the new API before upgrading to the next release, otherwise your project will no longer compile."")]]", @"                                          ^", @"1 error generated.", ];
223 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
224 Вызывает CheckEventGroup(logEvents, 1, 10, LogLevel.Error, KnownLogEvents.Compiler)
226 Объявляет — LogValue fileProperty = (LogValue)logEvents[1].GetProperty("file");
227 Вызывает Assert.AreEqual(@"/mnt/horde/U5+RES+Inc+Min/Sync/Samples/Showcases/CitySample/Source/CitySampleEditor/Commandlets/NaniteMeshLodGroupUpdateCommandlet.cpp", fileProperty.Text)
228 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
230 Объявляет — LogValue noteProperty1 = logEvents[4].GetProperty<LogValue>("file");
231 Вызывает Assert.AreEqual(@"/mnt/horde/U5+RES+Inc+Min/Sync/Engine/Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h", noteProperty1.Text)
232 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty1.Type)
234 Объявляет — LogValue noteProperty2 = logEvents[7].GetProperty<LogValue>("file");
235 Вызывает Assert.AreEqual(@"/mnt/horde/U5+RES+Inc+Min/Sync/Engine/Source/Runtime/Core/Public/Misc/CoreMiscDefines.h", noteProperty2.Text)
```

<a id="sym-14911"></a>

## ClangEventMatcher3

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 239 · method

```
ClangEventMatcher3()
```

AST · строки 239–262

```
241 Объявляет — string[] lines = [ @"In file included from ../Intermediate/Build/Windows/UnrealGame/Development/Launch/Module.Launch.cpp:2:", @"Engine/Platforms/Windows/Source/Runtime/Launch/Private/LaunchWindows.cpp(95,15): error: member access into incomplete type 'FConfigCacheIni'", @"                        if (GConfig->GetBool(TEXT(""/Script/WindowsRuntimeSettings.WindowsRuntimeSettings""), TEXT(""bRouteGameUserSettingsToSaveGame""), bUseSaveForGameUserSettings, GEngineIni) && bUseSaveForGameUserSettings)", @"                                   ^", @"Engine/Source/Runtime/Core/Public/CoreGlobals.h(16,7): note: forward declaration of 'FConfigCacheIni'", @"class FConfigCacheIni;", @"      ^", ];
252 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
253 Вызывает CheckEventGroup(logEvents, 0, 7, LogLevel.Error, KnownLogEvents.Compiler)
255 Объявляет — LogValue fileProperty = (LogValue)logEvents[1].GetProperty("file");
256 Вызывает Assert.AreEqual(@"Engine/Platforms/Windows/Source/Runtime/Launch/Private/LaunchWindows.cpp", fileProperty.Text)
257 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
259 Объявляет — LogValue noteProperty1 = logEvents[4].GetProperty<LogValue>("file");
260 Вызывает Assert.AreEqual(@"Engine/Source/Runtime/Core/Public/CoreGlobals.h", noteProperty1.Text)
261 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty1.Type)
```

<a id="sym-14912"></a>

## ClangEventMatcher4

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 265 · method

```
ClangEventMatcher4()
```

AST · строки 265–329

```
267 Объявляет — string[] lines = [ @"In file included from D:/build/++UE5/Sync/Engine/Intermediate/Build/Android/UnrealGame/Inc/NavigationSystem/UHT/AbstractNavData.gen.cpp:8:", @"Engine/Source/Runtime/NavigationSystem/Public/AbstractNavData.h(45,2): error: allocating an object of abstract class type 'AAbstractNavData'", @"        GENERATED_BODY()", @"        ^", @"Engine/Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h(687,29): note: expanded from macro 'GENERATED_BODY'", @"#define GENERATED_BODY(...) BODY_MACRO_COMBINE(CURRENT_FILE_ID,_,__LINE__,_GENERATED_BODY);", @"                            ^", @"D:/build/++UE5/Sync/Engine/Source/Runtime/CoreUObject/Public\UObject/ObjectMacros.h(682,37): note: expanded from macro 'BODY_MACRO_COMBINE'", @"#define BODY_MACRO_COMBINE(A,B,C,D) BODY_MACRO_COMBINE_INNER(A,B,C,D)", @"                                    ^", @"D:/build/++UE5/Sync/Engine/Source/Runtime/CoreUObject/Public\UObject/ObjectMacros.h(681,43): note: expanded from macro 'BODY_MACRO_COMBINE_INNER'", @"#define BODY_MACRO_COMBINE_INNER(A,B,C,D) A##B##C##D", @"                                          ^", @"<scratch space>(114,1): note: expanded from here", @"FID_Engine_Source_Runtime_NavigationSystem_Public_AbstractNavData_h_45_GENERATED_BODY", @"^", @"D:/build/++UE5/Sync/Engine/Intermediate/Build/Android/UnrealGame/Inc/NavigationSystem/UHT\AbstractNavData.generated.h(82,2): note: expanded from macro 'FID_Engine_Source_Runtime_NavigationSystem_Public_AbstractNavData_h_45_GENERATED_BODY'", @"        FID_Engine_Source_Runtime_NavigationSystem_Public_AbstractNavData_h_45_ENHANCED_CONSTRUCTORS \",
				@" ^",
				@"D:/build/++UE5/Sync/Engine/Intermediate/Build/Android/UnrealGame/Inc/NavigationSystem/UHT\AbstractNavData.generated.h(59,53): note: expanded from macro 'FID_Engine_Source_Runtime_NavigationSystem_Public_AbstractNavData_h_45_ENHANCED_CONSTRUCTORS'",
				@" DEFINE_DEFAULT_OBJECT_INITIALIZER_CONSTRUCTOR_CALL(AAbstractNavData)",
				@" ^",
				@"D:/build/++UE5/Sync/Engine/Source/Runtime/NavigationSystem/Public/NavigationData.h(836,15): note: unimplemented pure virtual method 'FindOverlappingEdges' in 'AAbstractNavData'",
				@" virtual bool FindOverlappingEdges(const FNavLocation& StartLocation, TConstArrayView<FVector> ConvexPolygon, TArray<FVector>& OutEdges, FSharedConstNavQueryFilter Filter = NULL, const UObject* Querier = NULL) const PURE_VIRTUAL(ANavigationData::FindOverlappingEdges, return false;);",
				@" ^",
				@"1 error generated." ];
297 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
298 Вызывает CheckEventGroup(logEvents, 0, 25, LogLevel.Error, KnownLogEvents.Compiler)
300 Объявляет — LogValue fileProperty = (LogValue)logEvents[1].GetProperty("file");
301 Вызывает Assert.AreEqual(@"Engine/Source/Runtime/NavigationSystem/Public/AbstractNavData.h", fileProperty.Text)
302 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
304 Объявляет — LogValue noteProperty1 = logEvents[4].GetProperty<LogValue>("file");
305 Вызывает Assert.AreEqual(@"Engine/Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h", noteProperty1.Text)
306 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty1.Type)
308 Объявляет — LogValue noteProperty2 = logEvents[7].GetProperty<LogValue>("file");
309 Вызывает Assert.AreEqual(@"D:/build/++UE5/Sync/Engine/Source/Runtime/CoreUObject/Public\UObject/ObjectMacros.h", noteProperty2.Text)
310 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty2.Type)
312 Объявляет — LogValue noteProperty3 = logEvents[10].GetProperty<LogValue>("file");
313 Вызывает Assert.AreEqual(@"D:/build/++UE5/Sync/Engine/Source/Runtime/CoreUObject/Public\UObject/ObjectMacros.h", noteProperty3.Text)
314 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty3.Type)
316 Вызывает Assert.IsFalse(logEvents[13].TryGetProperty<LogValue>("file", out _))
318 Объявляет — LogValue noteProperty5 = logEvents[16].GetProperty<LogValue>("file");
319 Вызывает Assert.AreEqual(@"D:/build/++UE5/Sync/Engine/Intermediate/Build/Android/UnrealGame/Inc/NavigationSystem/UHT\AbstractNavData.generated.h", noteProperty5.Text)
320 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty5.Type)
322 Объявляет — LogValue noteProperty6 = logEvents[19].GetProperty<LogValue>("file");
323 Вызывает Assert.AreEqual(@"D:/build/++UE5/Sync/Engine/Intermediate/Build/Android/UnrealGame/Inc/NavigationSystem/UHT\AbstractNavData.generated.h", noteProperty6.Text)
324 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty6.Type)
326 Объявляет — LogValue noteProperty7 = logEvents[22].GetProperty<LogValue>("file");
327 Вызывает Assert.AreEqual(@"D:/build/++UE5/Sync/Engine/Source/Runtime/NavigationSystem/Public/NavigationData.h", noteProperty7.Text)
328 Вызывает Assert.AreEqual(LogValueType.SourceFile, noteProperty7.Type)
```

<a id="sym-14913"></a>

## ClangEventMatcher5

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 332 · method

```
ClangEventMatcher5()
```

AST · строки 332–351

```
334 Объявляет — string[] lines = [ @"Module.StateTreeModule.cpp (0:25.07 at +6:14)", @"In file included from ..\Plugins\Runtime\StateTree\Intermediate\Build\Win64\UnrealEditor\Debug\StateTreeModule\Module.StateTreeModule.cpp:10:", @"In file included from .\../Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTree.cpp:8:", @"Engine/Source/Runtime/AssetRegistry/Public/AssetData.h(6,9): warning: Runtime\AssetRegistry\Public\AssetData.h(6): warning: #include AssetRegistry/AssetData.h instead of AssetData.h [-W#pragma-messages]", @"#pragma message (__FILE__""(6): warning: #include AssetRegistry/AssetData.h instead of AssetData.h"")", @"        ^", @"1 warning generated." ];
345 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
346 Вызывает CheckEventGroup(logEvents, 1, 5, LogLevel.Warning, KnownLogEvents.Compiler)
348 Объявляет — LogValue fileProperty = (LogValue)logEvents[2].GetProperty("file");
349 Вызывает Assert.AreEqual(@"Engine/Source/Runtime/AssetRegistry/Public/AssetData.h", fileProperty.Text)
350 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
```

<a id="sym-14914"></a>

## ClangEventMatcher6

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 354 · method

```
ClangEventMatcher6()
```

AST · строки 354–399

```
356 Объявляет — string[] lines = [ @"[19884/26184] Compile KismetCastingUtils.cpp", @"In file included from Editor/KismetCompiler/Private/KismetCastingUtils.cpp:3:", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Public/KismetCastingUtils.h:33:3: error: unknown type name 'UEdGraphNode'; did you mean 'UEdGraphPin'?", @"                UEdGraphNode* TargetNode = nullptr;", @"                ^~~~~~~~~~~~", @"                UEdGraphPin", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Public/KismetCastingUtils.h:10:7: note: 'UEdGraphPin' declared here", @"class UEdGraphPin;", @"      ^", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Public/KismetCastingUtils.h:47:110: error: unknown type name 'UEdGraphNode'; did you mean 'UEdGraphPin'?", @"        KISMETCOMPILER_API FBPTerminal* MakeImplicitCastTerminal(FKismetFunctionContext& Context, UEdGraphPin* Net, UEdGraphNode* SourceNode = nullptr);", @"                                                                                                                    ^~~~~~~~~~~~", @"                                                                                                                    UEdGraphPin", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Public/KismetCastingUtils.h:10:7: note: 'UEdGraphPin' declared here", @"class UEdGraphPin;", @"      ^", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp:34:88: error: cannot initialize a member subobject of type 'UEdGraphPin *' with an lvalue of type 'UEdGraphNode *'", @"                Context.ImplicitCastMap.Add(DestinationPin, FImplicitCastParams{Conversion, NewTerm, OwningNode});", @"                                                                                                     ^~~~~~~~~~", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp:121:78: error: cannot initialize a parameter of type 'UEdGraphNode *' with an lvalue of type 'UEdGraphPin *const'", @"        FBlueprintCompiledStatement& CastStatement = Context.AppendStatementForNode(CastParams.TargetNode);", @"                                                                                    ^~~~~~~~~~~~~~~~~~~~~", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Public/KismetCompiledFunctionContext.h:265:68: note: passing argument to parameter 'Node' here", @"        FBlueprintCompiledStatement& AppendStatementForNode(UEdGraphNode* Node)", @"                                                                          ^", @"/Users/build/Build/++UE5/Sync/Engine/Source/Editor/KismetCompiler/Private/KismetCastingUtils.cpp:121:31: error: non-const lvalue reference to type 'FBlueprintCompiledStatement' cannot bind to a temporary of type 'FBlueprintCompiledStatement'", @"        FBlueprintCompiledStatement& CastStatement = Context.AppendStatementForNode(CastParams.TargetNode);", @"                                     ^               ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"5 errors generated." ];
389 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
390 Вызывает CheckEventGroup(logEvents.Slice(0, 9), 0, 9, LogLevel.Error, KnownLogEvents.Compiler)
391 Вызывает CheckEventGroup(logEvents.Slice(9, 7), 9, 7, LogLevel.Error, KnownLogEvents.Compiler)
392 Вызывает CheckEventGroup(logEvents.Slice(16, 3), 16, 3, LogLevel.Error, KnownLogEvents.Compiler)
393 Вызывает CheckEventGroup(logEvents.Slice(19, 6), 19, 6, LogLevel.Error, KnownLogEvents.Compiler)
394 Вызывает CheckEventGroup(logEvents.Slice(25, 3), 25, 3, LogLevel.Error, KnownLogEvents.Compiler)
396 Объявляет — LogValue fileProperty = (LogValue)logEvents[1].GetProperty("file");
397 Вызывает Assert.AreEqual(@"Editor/KismetCompiler/Private/KismetCastingUtils.cpp", fileProperty.Text)
398 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
```

<a id="sym-14915"></a>

## ClangEventMatcher7

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 402 · method

```
ClangEventMatcher7()
```

AST · строки 402–416

```
404 Объявляет — string[] lines = [ @"In file included from ../Plugins/FX/Niagara/Intermediate/Build/Linux/B4D820EA/UnrealEditor/Development/NiagaraEditor/Module.NiagaraEditor.1_of_12.cpp:25:", @"Engine/Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp:31:10: fatal error: 'Framework/Multibox/MultiBoxBuilder.h' file not found" ];
410 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
411 Вызывает CheckEventGroup(logEvents, 0, 2, LogLevel.Error, KnownLogEvents.Compiler)
413 Объявляет — LogValue fileProperty = (LogValue)logEvents[1].GetProperty("file");
414 Вызывает Assert.AreEqual(@"Engine/Plugins/FX/Niagara/Source/NiagaraEditor/Private/Customizations/NiagaraTypeCustomizations.cpp", fileProperty.Text)
415 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
```

<a id="sym-14916"></a>

## ClangEventMatcher8

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 419 · method

```
ClangEventMatcher8()
```

AST · строки 419–544

```
421 Объявляет — string[] lines = [ @"[332/1772] Analyze graph_viewer.cc", // group 1 @"In file included from Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:4:", @"In file included from Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Internal/core/graph/graph_viewer.h:6:", @"In file included from Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Internal/core/graph/graph.h:31:", @"In file included from ../Plugins/Experimental/NNI/Source/ThirdParty/Deps/gsl/gsl:31:", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/Deps/gsl/gsl-lite.hpp:3217:12: warning: Forwarding reference passed to std::move(), which may unexpectedly cause lvalues to be moved; use std::forward() instead [bugprone-move-forwarding-reference]", @"    return std::move( p );", @"           ^", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/Deps/gsl/gsl-lite.hpp:3217:12: note: Forwarding reference passed to std::move(), which may unexpectedly cause lvalues to be moved; use std::forward() instead", // group 2 @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:89:26: warning: Access to field 'nodes' results in a dereference of a null pointer (loaded from variable 'filter_info') [core.NullDereference]", @"    for (NodeIndex idx : filter_info->nodes) {", @"                         ^", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:45:26: note: Passing null pointer value via 2nd parameter 'filter_info'", @"    : GraphViewer(graph, nullptr) {", @"                         ^~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:45:7: note: Calling constructor for 'GraphViewer'", @"    : GraphViewer(graph, nullptr) {", @"      ^~~~~~~~~~~~~~~~~~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:56:11: note: 'filter_info' is null", @"          filter_info ? [this](NodeIndex idx) { return filtered_node_indices_.count(idx) == 0; }", @"          ^~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:56:11: note: '?' condition is false", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:83:7: note: Calling '~function'", @"      },", @"      ^", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:2547:43: note: Calling '~__value_func'", @"function<_Rp(_ArgTypes...)>::~function() {}", @"                                          ^", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:1843:9: note: Taking true branch", @"        if ((void*)__f_ == &__buf_)", @"        ^", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:1844:13: note: Calling '__func::destroy'", @"            __f_->destroy();", @"            ^~~~~~~~~~~~~~~", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:1714:5: note: Calling '__alloc_func::destroy'", @"    __f_.destroy();", @"    ^~~~~~~~~~~~~~", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:1577:32: note: Value assigned to field 'filter_info_', which participates in a condition later", @"    void destroy() _NOEXCEPT { __f_.~__compressed_pair<_Target, _Alloc>(); }", @"                               ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:1714:5: note: Returning from '__alloc_func::destroy'", @"    __f_.destroy();", @"    ^~~~~~~~~~~~~~", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:1844:13: note: Returning from '__func::destroy'", @"            __f_->destroy();", @"            ^~~~~~~~~~~~~~~", @"/Applications/Xcode-v13.2.1.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/c++/v1/functional:2547:43: note: Returning from '~__value_func'", @"function<_Rp(_ArgTypes...)>::~function() {}", @"                                          ^", @"/Users/build/Build/++UE5/Sync/Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:83:7: note: Returning from '~function'", @"      },", @"      ^", @"/Users/build/Build/++UE5/Sync/Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:87:7: note: Assuming field 'filter_info_' is non-null", @"  if (filter_info_) {", @"      ^~~~~~~~~~~~", @"/Users/build/Build/++UE5/Sync/Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:87:3: note: Taking true branch", @"  if (filter_info_) {", @"  ^", @"/Users/build/Build/++UE5/Sync/Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:89:26: note: Access to field 'nodes' results in a dereference of a null pointer (loaded from variable 'filter_info')", @"    for (NodeIndex idx : filter_info->nodes) {", @"                         ^~~~~~~~~~~", // group 3 @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:119:5: warning: Method called on moved-from object 'nodes_in_topological_order_' of type 'std::vector' [cplusplus.Move]", @"    nodes_in_topological_order_.reserve(filter_info->nodes.size());", @"    ^", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:49:7: note: Calling constructor for 'GraphViewer'", @"    : GraphViewer(graph, &filter_info) {", @"      ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:56:11: note: 'filter_info' is non-null", @"          filter_info ? [this](NodeIndex idx) { return filtered_node_indices_.count(idx) == 0; }", @"          ^~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:56:11: note: '?' condition is true", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:87:7: note: Assuming field 'filter_info_' is non-null", @"  if (filter_info_) {", @"      ^~~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:87:3: note: Taking true branch", @"  if (filter_info_) {", @"  ^", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:118:23: note: Object 'nodes_in_topological_order_' of type 'std::vector' is left in a valid but unspecified state after move", @"    auto orig_order = std::move(nodes_in_topological_order_);", @"                      ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:119:5: note: Method called on moved-from object 'nodes_in_topological_order_' of type 'std::vector'", @"    nodes_in_topological_order_.reserve(filter_info->nodes.size());", @"    ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", // group 4 @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:145:5: warning: Method called on moved-from object 'nodes_in_topological_order_with_priority_' of type 'std::vector' [cplusplus.Move]", @"    nodes_in_topological_order_with_priority_.reserve(filter_info->nodes.size());", @"    ^", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:49:7: note: Calling constructor for 'GraphViewer'", @"    : GraphViewer(graph, &filter_info) {", @"      ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:56:11: note: 'filter_info' is non-null", @"          filter_info ? [this](NodeIndex idx) { return filtered_node_indices_.count(idx) == 0; }", @"          ^~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:56:11: note: '?' condition is true", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:87:7: note: Assuming field 'filter_info_' is non-null", @"  if (filter_info_) {", @"      ^~~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:87:3: note: Taking true branch", @"  if (filter_info_) {", @"  ^", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:144:32: note: Object 'nodes_in_topological_order_with_priority_' of type 'std::vector' is left in a valid but unspecified state after move", @"    auto orig_priority_order = std::move(nodes_in_topological_order_with_priority_);", @"                               ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"Engine/Plugins/Experimental/NNI/Source/ThirdParty/ORT_4_1/Private/core/graph/graph_viewer.cc:145:5: note: Method called on moved-from object 'nodes_in_topological_order_with_priority_' of type 'std::vector'", @"    nodes_in_topological_order_with_priority_.reserve(filter_info->nodes.size());", @"    ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", @"4 warnings generated" ];
539 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
540 Вызывает CheckEventGroup(logEvents.Slice(0, 8), 1, 8, LogLevel.Warning, KnownLogEvents.Compiler)
541 Вызывает CheckEventGroup(logEvents.Slice(8, 52), 9, 52, LogLevel.Warning, KnownLogEvents.Compiler)
542 Вызывает CheckEventGroup(logEvents.Slice(60, 22), 61, 22, LogLevel.Warning, KnownLogEvents.Compiler)
543 Вызывает CheckEventGroup(logEvents.Slice(82, 22), 83, 22, LogLevel.Warning, KnownLogEvents.Compiler)
```

<a id="sym-14917"></a>

## ClangEventMatcher9

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 547 · method

```
ClangEventMatcher9()
```

AST · строки 547–560

```
549 Объявляет — string[] lines = [ @"[421/1292] Compile Module.ApplicationCore.cpp", @"In file included from Engine/Intermediate/Build/IOS/UnrealGame/Development/ApplicationCore/Module.ApplicationCore.cpp:14:", @"Engine/Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityCache.cpp:119:26: error: implicit conversion loses floating-point precision: 'CGFloat' (aka 'double') to 'const float' [-Werror,-Wimplicit-float-conversion]", @"                                        const float Scale = [IOSAppDelegate GetDelegate].IOSView.contentScaleFactor;", @"                                                    ~~~~~   ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~", ];
558 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
559 Вызывает CheckEventGroup(logEvents, 0, 5, LogLevel.Error, KnownLogEvents.Compiler)
```

<a id="sym-14918"></a>

## IOSCompileErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 563 · method

```
IOSCompileErrorMatcher()
```

AST · строки 563–586

```
565 Объявляет — string[] lines = [ @"  [76/9807] Compile MemoryChunkStoreStatistics.cpp", @"  /Users/build/Build/++UE4/Sync/Engine/Plugins/Runtime/AR/AzureSpatialAnchorsForARKit/Source/AzureSpatialAnchorsForARKit/Private/AzureSpatialAnchorsForARKit.cpp:7:48: error: unknown type name 'AzureSpatialAnchorsForARKit'; did you mean 'FAzureSpatialAnchorsForARKit'?", @"  IMPLEMENT_MODULE(FAzureSpatialAnchorsForARKit, AzureSpatialAnchorsForARKit)", @"                                                 ^~~~~~~~~~~~~~~~~~~~~~~~~~~", @"                                                 FAzureSpatialAnchorsForARKit", @"  /Users/build/Build/++UE4/Sync/Engine/Plugins/Runtime/AR/AzureSpatialAnchorsForARKit/Source/AzureSpatialAnchorsForARKit/Public/AzureSpatialAnchorsForARKit.h:10:7: note: 'FAzureSpatialAnchorsForARKit' declared here", @"  class FAzureSpatialAnchorsForARKit : public FAzureSpatialAnchorsBase, public IModuleInterface", @"        ^" ];
577 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
578 Вызывает CheckEventGroup(logEvents, 0, 8, LogLevel.Error, KnownLogEvents.Compiler)
580 Объявляет — LogEvent logEvent = logEvents[1];
581 Вызывает Assert.AreEqual("7", logEvent.GetProperty("line").ToString())
582 Вызывает Assert.AreEqual("48", logEvent.GetProperty("column").ToString())
584 Объявляет — LogValue fileProperty = logEvent.GetProperty<LogValue>("file");
585 Вызывает Assert.AreEqual("/Users/build/Build/++UE4/Sync/Engine/Plugins/Runtime/AR/AzureSpatialAnchorsForARKit/Source/AzureSpatialAnchorsForARKit/Private/AzureSpatialAnchorsForARKit.cpp", fileProperty.Text)
```

<a id="sym-14919"></a>

## LinkerEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 589 · method

```
LinkerEventMatcher()
```

AST · строки 589–625

```
592 Объявляет — List<LogEvent> logEvents = Parse(@"  TP_VehicleAdvPawn.cpp.obj : error LNK2019: unresolved external symbol ""__declspec(dllimport) private: static class UClass * __cdecl UPhysicalMaterial::GetPrivateStaticClass(void)"" (__imp_?GetPrivateStaticClass@UPhysicalMaterial@@CAPEAVUClass@@XZ) referenced in function ""class UPhysicalMaterial * __cdecl ConstructorHelpersInternal::FindOrLoadObject<class UPhysicalMaterial>(class FString &,unsigned int)"" (??$FindOrLoadObject@VUPhysicalMaterial@@@ConstructorHelpersInternal@@YAPEAVUPhysicalMaterial@@AEAVFString@@I@Z)");
593 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
594 Вызывает Assert.AreEqual("__declspec(dllimport) private: static class UClass * __cdecl UPhysicalMaterial::GetPrivateStaticClass(void)", logEvents[0].GetProperty("symbol").ToString())
598 Объявляет — List<LogEvent> logEvents = Parse(@"  D:\Build\++UE4\Sync\Templates\TP_VehicleAdv\Binaries\Win64\UE4Editor-TP_VehicleAdv.dll : fatal error LNK1120: 1 unresolved externals");
599 Вызывает Assert.AreEqual(1, logEvents.Count)
600 Вызывает Assert.AreEqual(LogLevel.Error, logEvents[0].Level)
605 Объявляет — string[] lines = [ @"tool 19.50.0.12 (rel,tool,19.500 @527452 x64) D:\Workspaces\AutoSDK\HostWin64\9.508.001\9.500\host_tools\bin\tool.exe", @"Link : error: L0039: reference to undefined symbol `UProjectPlayControllerComponent::HandleMoveToolSpawnedActor(ATestGameCreativeMoveTool*, AActor*, bool)' in file ""D:\Workspaces\TestGame\TestGame\Intermediate\Build\Win64\TestGame\Development\ProjectPlayGameRuntime\Module.ProjectPlayGameRuntime.gen.cpp.o""\",
					@"Link : error: L0039: reference to undefined symbol `UProjectPlayControllerComponent::HandleWeaponEquipped(ATestGameWeapon*, ATestGameWeapon*)' in file ""D:\Workspaces\TestGame\TestGame\Intermediate\Build\Win64\TestGameClient\Development\ProjectPlayGameRuntime\Module.ProjectPlayGameRuntime.gen.cpp.o""\",
					@"Module.ProjectPlayGameRuntime.gen.cpp : error: L0039: reference to undefined symbol `UProjectPlayControllerComponent::HandleMoveToolSpawnedActor(ATestGameMoveTool*, AActor*, bool)' in file ""D:\Workspaces\TestGame\TestGame\Intermediate\Build\Win64\TestGameClient\Development\ProjectPlayGameRuntime\Module.ProjectPlayGameRuntime.gen.cpp.o""\",
					@"Module.ProjectPlayGameRuntime.gen.cpp : error: L0039: reference to undefined symbol `UProjectPlayControllerComponent::HandleWeaponEquipped(ATestGameWeapon*, ATestGameWeapon*)' in file ""D:\Workspaces\TestGame\TestGame\Intermediate\Build\Win64\TestGame\Development\ProjectPlayGameRuntime\Module.ProjectPlayGameRuntime.gen.cpp.o""\",
					@"orbis-clang: error: linker command failed with exit code 1 (use -v to see invocation)" ];
615 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
616 Вызывает Assert.AreEqual(5, logEvents.Count)
617 Вызывает CheckEventGroup(logEvents.Slice(0, 5), 1, 5, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
619 Вызывает Assert.AreEqual("UProjectPlayControllerComponent::HandleMoveToolSpawnedActor(ATestGameCreativeMoveTool*, AActor*, bool)", logEvents[0].GetProperty("symbol").ToString())
620 Вызывает Assert.AreEqual("UProjectPlayControllerComponent::HandleWeaponEquipped(ATestGameWeapon*, ATestGameWeapon*)", logEvents[1].GetProperty("symbol").ToString())
621 Вызывает Assert.AreEqual("UProjectPlayControllerComponent::HandleMoveToolSpawnedActor(ATestGameMoveTool*, AActor*, bool)", logEvents[2].GetProperty("symbol").ToString())
622 Вызывает Assert.AreEqual("UProjectPlayControllerComponent::HandleWeaponEquipped(ATestGameWeapon*, ATestGameWeapon*)", logEvents[3].GetProperty("symbol").ToString())
```

<a id="sym-14920"></a>

## LinkerFatalEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 628 · method

```
LinkerFatalEventMatcher()
```

AST · строки 628–644

```
630 Объявляет — string[] lines = [ @"  webrtc.lib(celt.obj) : error LNK2005: tf_select_table already defined in celt.lib(celt.obj)", @"     Creating library D:\Build\++UE4\Sync\Engine\Binaries\Win64\UE4Game.lib and object D:\Build\++UE4\Sync\Engine\Binaries\Win64\UE4Game.exp", @"  Engine\Binaries\Win64\UE4Game.exe: fatal error LNK1169: one or more multiply defined symbols found" ];
637 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
638 Вызывает Assert.AreEqual(2, logEvents.Count)
640 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Error, KnownLogEvents.Linker_DuplicateSymbol)
641 Вызывает Assert.AreEqual("tf_select_table", logEvents[0].GetProperty("symbol").ToString())
643 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 2, 1, LogLevel.Error, KnownLogEvents.Linker)
```

<a id="sym-14921"></a>

## LinkEventMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 647 · method

```
LinkEventMatcher()
```

AST · строки 647–660

```
649 Объявляет — string[] lines = [ @"  Undefined symbols for architecture x86_64:", @"    ""FUdpPingWorker::SendDataSize"", referenced from:", @"        FUdpPingWorker::SendPing(FSocket&, unsigned char*, unsigned int, FInternetAddr const&, UDPPing::FUdpPingPacket&, double&) in Module.Icmp.cpp.o", @"  ld: symbol(s) not found for architecture x86_64", @"  clang: error: linker command failed with exit code 1 (use -v to see invocation)", ];
658 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
659 Вызывает CheckEventGroup(logEvents, 0, 5, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
```

<a id="sym-14922"></a>

## LinkEventMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 663 · method

```
LinkEventMatcher2()
```

AST · строки 663–680

```
665 Объявляет — string[] lines = [ @"  ld.lld.exe: error: undefined symbol: Foo::Bar() const", @"  ld.lld.exe: error: undefined symbol: Foo::Bar2() const", ];
671 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
672 Вызывает Assert.AreEqual(2, logEvents.Count)
673 Вызывает CheckEventGroup(logEvents, 0, 2, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
675 Объявляет — LogValue symbolProperty = (LogValue)logEvents[0].GetProperty("symbol");
676 Вызывает Assert.AreEqual("Foo::Bar", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
678 Объявляет — LogValue symbolProperty2 = (LogValue)logEvents[1].GetProperty("symbol");
679 Вызывает Assert.AreEqual("Foo::Bar2", symbolProperty2.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14923"></a>

## LinkEventMatcher3

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 683 · method

```
LinkEventMatcher3()
```

AST · строки 683–698

```
685 Объявляет — string[] lines = [ @"  prospero-lld: error: undefined symbol: USkeleton::GetBlendProfile(FName const&)", @"  >>> referenced by Module.Frosty.cpp", @"  >>>               D:\\build\\UE5M+Inc\\Sync\\Collaboration\\Frosty\\Frosty\\Intermediate\\Build\\PS5\\Frosty\\Development\\Frosty\\Module.Frosty.cpp.o:(UFrostyAnimInstance::GetBlendProfile(FName const&))", @"  prospero-clang: error: linker command failed with exit code 1 (use -v to see invocation)" ];
693 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
694 Вызывает CheckEventGroup(logEvents, 0, 4, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
696 Объявляет — LogValue symbolProperty = (LogValue)logEvents[0].GetProperty("symbol");
697 Вызывает Assert.AreEqual("USkeleton::GetBlendProfile", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14924"></a>

## LinkEventMatcher4

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 701 · method

```
LinkEventMatcher4()
```

AST · строки 701–715

```
703 Объявляет — string[] lines = [ @"Engine/Source/Module.DataInterface.cpp : error: L0019: symbol `IMPLEMENT_MODULE_DataInterface' multiply defined", @"Engine/Source/Module.DataInterface.cpp : error:  ...first in ""D:\build\U5M+Inc\Sync\EngineTest\Intermediate\Build\PS4\EngineTest\Development\DataInterfaceGraph\Module.DataInterfaceGraph.cpp.o""", @"Engine/Source/Module.DataInterface.cpp : error:  ...now in ""D:\build\U5M+Inc\Sync\EngineTest\Intermediate\Build\PS4\EngineTest\Development\DataInterface\Module.DataInterface.cpp.o"".", ];
710 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
711 Вызывает CheckEventGroup(logEvents, 0, 3, LogLevel.Error, KnownLogEvents.Linker_DuplicateSymbol)
713 Объявляет — LogValue symbolProperty = (LogValue)logEvents[0].GetProperty("symbol");
714 Вызывает Assert.AreEqual("IMPLEMENT_MODULE_DataInterface", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14925"></a>

## LinkEventMatcher5

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 718 · method

```
LinkEventMatcher5()
```

AST · строки 718–728

```
720 Объявляет — string[] lines = [ @"  lld-link: error: Malformed block", ];
725 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
726 Вызывает Assert.AreEqual(1, logEvents.Count)
727 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Linker)
```

<a id="sym-14926"></a>

## LinkEventMatcher6

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 731 · method

```
LinkEventMatcher6()
```

AST · строки 731–741

```
733 Объявляет — string[] lines = [ @"clang++: error: clang frontend command failed due to signal (use -v to see invocation)" ];
738 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
739 Вызывает Assert.AreEqual(1, logEvents.Count)
740 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Linker)
```

<a id="sym-14927"></a>

## MacLinkErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 744 · method

```
MacLinkErrorMatcher()
```

AST · строки 744–758

```
746 Объявляет — string[] lines = [ @"   Undefined symbols for architecture arm64:", @"     ""Foo::Bar() const"", referenced from:" ];
752 Объявляет — List<LogEvent> logEvents = Parse(lines);
753 Вызывает CheckEventGroup(logEvents, 0, 2, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
755 Объявляет — LogValue symbolProperty = (LogValue)logEvents[1].GetProperty("symbol");
756 Вызывает Assert.AreEqual(LogValueType.Symbol, symbolProperty.Type)
757 Вызывает Assert.AreEqual("Foo::Bar", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14928"></a>

## MacLinkEventMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 761 · method

```
MacLinkEventMatcher2()
```

AST · строки 761–779

```
763 Объявляет — string[] lines = [ @"  Undefined symbols for architecture x86_64:", @"    ""_OBJC_CLASS_$_NSAppleScript"", referenced from:", @"        objc-class-ref in libsupp.a(macutil.o)", @"    ""_OBJC_CLASS_$_NSString"", referenced from:", @"        objc-class-ref in libsupp.a(macutil.o)", @"    ""_OBJC_CLASS_$_NSBundle"", referenced from:", @"        objc-class-ref in libsupp.a(macutil.o)", @"    ""_CGSessionCopyCurrentDictionary"", referenced from:", @"        _WindowServicesAvailable in libsupp.a(macutil.o)", @"  ld: symbol(s) not found for architecture x86_64" ];
777 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
778 Вызывает CheckEventGroup(logEvents, 0, 10, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
```

<a id="sym-14929"></a>

## LinuxLinkErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 782 · method

```
LinuxLinkErrorMatcher()
```

AST · строки 782–797

```
784 Объявляет — string[] lines = [ @"  ld.lld: error: unable to find library -lstdc++", @"  clang++: error: linker command failed with exit code 1 (use -v to see invocation)", @"  ld.lld: error: unable to find library -lstdc++", @"  clang++: error: linker command failed with exit code 1 (use -v to see invocation)" ];
792 Объявляет — List<LogEvent> logEvents = Parse(lines);
793 Вызывает Assert.AreEqual(4, logEvents.Count)
795 Вызывает CheckEventGroup(logEvents.Slice(0, 2), 0, 2, LogLevel.Error, KnownLogEvents.Linker)
796 Вызывает CheckEventGroup(logEvents.Slice(2, 2), 2, 2, LogLevel.Error, KnownLogEvents.Linker)
```

<a id="sym-14930"></a>

## AndroidLinkErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 800 · method

```
AndroidLinkErrorMatcher()
```

AST · строки 800–812

```
802 Объявляет — string[] lines = [ @"   Foo.o:(.data.rel.ro + 0x5d88): undefined reference to `Foo::Bar()'" ];
807 Объявляет — List<LogEvent> logEvents = Parse(lines);
808 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
810 Объявляет — LogValue symbolProperty = (LogValue)logEvents[0].GetProperty("symbol");
811 Вызывает Assert.AreEqual("Foo::Bar", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14931"></a>

## AndroidLinkWarningMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 815 · method

```
AndroidLinkWarningMatcher()
```

AST · строки 815–830

```
817 Объявляет — string[] lines = [ @"  ld.lld: warning: found local symbol '__bss_start__' in global part of symbol table in file D:/Build/++UE4/Sync/Engine/Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/libs/arm64-v8a/ndk21.3.6528147/c++_shared\libplaycore.so", @"  ld.lld: warning: found local symbol '_bss_end__' in global part of symbol table in file D:/Build/++UE4/Sync/Engine/Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/libs/arm64-v8a/ndk21.3.6528147/c++_shared\libplaycore.so", @"  ld.lld: warning: found local symbol '_edata' in global part of symbol table in file D:/Build/++UE4/Sync/Engine/Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/libs/arm64-v8a/ndk21.3.6528147/c++_shared\libplaycore.so", @"  ld.lld: warning: found local symbol '__bss_end__' in global part of symbol table in file D:/Build/++UE4/Sync/Engine/Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/libs/arm64-v8a/ndk21.3.6528147/c++_shared\libplaycore.so", @"  ld.lld: warning: found local symbol '_end' in global part of symbol table in file D:/Build/++UE4/Sync/Engine/Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/libs/arm64-v8a/ndk21.3.6528147/c++_shared\libplaycore.so", @"  ld.lld: warning: found local symbol '__end__' in global part of symbol table in file D:/Build/++UE4/Sync/Engine/Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/libs/arm64-v8a/ndk21.3.6528147/c++_shared\libplaycore.so", @"  ld.lld: warning: found local symbol '__bss_start' in global part of symbol table in file D:/Build/++UE4/Sync/Engine/Plugins/Runtime/GooglePAD/Source/ThirdParty/play-core-native-sdk/libs/arm64-v8a/ndk21.3.6528147/c++_shared\libplaycore.so", ];
828 Объявляет — List<LogEvent> logEvents = Parse(lines);
829 Вызывает CheckEventGroup(logEvents, 0, 7, LogLevel.Warning, KnownLogEvents.Linker)
```

<a id="sym-14932"></a>

## LldLinkErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 833 · method

```
LldLinkErrorMatcher()
```

AST · строки 833–845

```
835 Объявляет — string[] lines = [ @"   ld.lld.exe: error: undefined symbol: Foo::Bar() const", ];
840 Объявляет — List<LogEvent> logEvents = Parse(lines);
841 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
843 Объявляет — LogValue symbolProperty = logEvents[0].GetProperty<LogValue>("symbol");
844 Вызывает Assert.AreEqual("Foo::Bar", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14933"></a>

## GnuLinkErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 848 · method

```
GnuLinkErrorMatcher()
```

AST · строки 848–860

```
850 Объявляет — string[] lines = [ @"   Link: error: L0039: reference to undefined symbol `Foo::Bar() const' in file", ];
855 Объявляет — List<LogEvent> logEvents = Parse(lines);
856 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
858 Объявляет — LogValue symbolProperty = logEvents[0].GetProperty<LogValue>("symbol");
859 Вызывает Assert.AreEqual("Foo::Bar", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14934"></a>

## MicrosoftLinkErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 863 · method

```
MicrosoftLinkErrorMatcher()
```

AST · строки 863–875

```
865 Объявляет — string[] lines = [ @"   Foo.cpp.obj : error LNK2001: unresolved external symbol ""private: virtual void __cdecl Foo::Bar(class UStruct const *,void const *,struct FAssetBundleData &,class FName,class TSet<void const *,struct DefaultKeyFuncs<void const *,0>,class FDefaultSetAllocator> &)const "" (?InitializeAssetBundlesFromMetadata_Recursive@UAssetManager@@EEBAXPEBVUStruct@@PEBXAEAUFAssetBundleData@@VFName@@AEAV?$TSet@PEBXU?$DefaultKeyFuncs@PEBX$0A@@@VFDefaultSetAllocator@@@@@Z)" ];
870 Объявляет — List<LogEvent> logEvents = Parse(lines);
871 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
873 Объявляет — LogValue symbolProperty = logEvents[0].GetProperty<LogValue>("symbol");
874 Вызывает Assert.AreEqual("Foo::Bar", symbolProperty.Properties![LogEventPropertyName.Identifier]?.ToString())
```

<a id="sym-14935"></a>

## IOSIgnoredLinkEvents

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 878 · method

```
IOSIgnoredLinkEvents()
```

AST · строки 878–889

```
880 Объявляет — string[] lines = [ @"ld: warning: Linker asked to preserve internal global: 'inflateEnd'", @"ld: warning: Linker asked to preserve internal global: 'inflateReset'", ];
886 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
887 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Information, KnownLogEvents.Linker)
888 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 1, 1, LogLevel.Information, KnownLogEvents.Linker)
```

<a id="sym-14936"></a>

## XoreaxErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 892 · method

```
XoreaxErrorMatcher()
```

AST · строки 892–913

```
894 Объявляет — string[] lines = [ @"--------------------Build System Warning---------------------------------------", @"Failed to connect to Coordinator:", @"    All builds will run in standalone mode.", @"--------------------Build System Warning (Agent 'Cloud_1p5rlm3rq_10 (Core #9)')", @"Remote tasks distribution:", @"    Tasks execution is impeded due to low agent responsiveness", @"-------------------------------------------------------------------------------", @"    LogXGEController: Warning: XGE's background service (BuildService.exe) is not running - service is likely disabled on this machine.", @"BUILD FAILED: Command failed (Result:1): C:\Program Files (x86)\IncrediBuild\xgConsole.exe ""d:\build\Sync\Engine\Programs\AutomationTool\Saved\Logs\UAT_XGE.xml"" /Rebuild /NoLogo /ShowAgent /ShowTime" ];
907 Объявляет — List<LogEvent> logEvents = Parse(lines);
908 Вызывает Assert.AreEqual(8, logEvents.Count)
909 Вызывает CheckEventGroup(logEvents.Slice(0, 3), 0, 3, LogLevel.Information, KnownLogEvents.Systemic_Xge_Standalone)
910 Вызывает CheckEventGroup(logEvents.Slice(3, 3), 3, 3, LogLevel.Information, KnownLogEvents.Systemic_Xge)
911 Вызывает CheckEventGroup(logEvents.Slice(6, 1), 7, 1, LogLevel.Information, KnownLogEvents.Systemic_Xge_ServiceNotRunning)
912 Вызывает CheckEventGroup(logEvents.Slice(7, 1), 8, 1, LogLevel.Error, KnownLogEvents.Systemic_Xge_BuildFailed)
```

<a id="sym-14937"></a>

## XoreaxErrorMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 916 · method

```
XoreaxErrorMatcher2()
```

AST · строки 916–937

```
918 Объявляет — string[] lines = [ @"--------------------Build Cache summary----------------------------------------", @"Build Tasks: 8042", @"Build Cache Efficiency: 0% (0 tasks)", @"New cache size: 17 GB", @"Updated 352 items (20 GB)", @"WARNING: 389 items (19.4 GB) removed from the cache due to reaching the cache size limit", @"", @"1 build system warning(s):", @"   - Build Cache performance hit", @"", @"Took 2515.0181741s to run xgConsole.exe, ExitCode=0", ];
933 Объявляет — List<LogEvent> logEvents = Parse(lines);
934 Вызывает Assert.AreEqual(3, logEvents.Count)
935 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 5, 1, LogLevel.Information, KnownLogEvents.Systemic_Xge_CacheLimit)
936 Вызывает CheckEventGroup(logEvents.Slice(1, 2), 7, 2, LogLevel.Information, KnownLogEvents.Systemic_Xge)
```

<a id="sym-14938"></a>

## XoreaxErrorMatcher3

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 940 · method

```
XoreaxErrorMatcher3()
```

AST · строки 940–961

```
942 Объявляет — string[] lines = [ @"Module.ExternalSource.cpp (Agent '10-99-199-46 (Core #3)', 0:16.43 at +23:42)", @"Default.rc2 (0:00.29 at +23:59)", @"--------------------Build System Error-----------------------------------------", @"Fatal error:", @"    Task queue management failed.", @"    Error starting Task 'clang-cl: Task: Env_0->Action1715_1 (Tool1715_1)' on machine 'Local CPU 8'", @"    Failed to map view of file mapping 0x082C at position 0:0 (0 bytes): Not enough memory resources are available to process this command (8)", @"-------------------------------------------------------------------------------", @"", @"--------------------Build Cache summary----------------------------------------", @"Build Tasks: 15751", @"Build Cache Efficiency: 0% (0 tasks)" ];
958 Объявляет — List<LogEvent> logEvents = Parse(lines);
959 Вызывает Assert.AreEqual(6, logEvents.Count)
960 Вызывает CheckEventGroup(logEvents, 2, 6, LogLevel.Error, KnownLogEvents.Systemic_Xge)
```

<a id="sym-14939"></a>

## XoreaxErrorMatcher4

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 964 · method

```
XoreaxErrorMatcher4()
```

AST · строки 964–985

```
966 Объявляет — string[] lines = [ @"--------------------Build Cache summary----------------------------------------", @"Build Tasks: 2007", @"Build Cache Efficiency: 0% (0 tasks)", @"New cache size: 24.9 GB", @"Updated 1899 items (9.8 GB)", @"WARNING: Several items removed from the cache due to reaching the cache size limit.", @"WARNING: The Build Cache is close to full, limiting your ability to benefit from previously cached data to speed up your builds. It is recommended to increase the cache size to be larger than the sum of all build artifacts that are cached.", @"1 build system warning(s):", @"   - Build Cache performance hit", @"Took 413.95489860000004s to run xgConsole.exe, ExitCode=0" ];
980 Объявляет — List<LogEvent> logEvents = Parse(lines);
981 Вызывает Assert.AreEqual(4, logEvents.Count)
982 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 5, 1, LogLevel.Information, KnownLogEvents.Systemic_Xge_CacheLimit)
983 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 6, 1, LogLevel.Information, KnownLogEvents.Systemic_Xge_CacheLimit)
984 Вызывает CheckEventGroup(logEvents.Slice(2, 2), 7, 2, LogLevel.Information, KnownLogEvents.Systemic_Xge)
```

<a id="sym-14940"></a>

## UhtErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 988 · method

```
UhtErrorMatcher()
```

AST · строки 988–1005

```
990 Объявляет — string[] lines = [ @"Parsing headers for UnrealEditor", @"  Running UnrealHeaderTool UnrealEditor ""/mnt/horde/FN+NC+PF/Sync/Engine/Intermediate/Build/Linux/B4D820EA/UnrealEditor/Development/UnrealEditor.uhtmanifest"" -LogCmds=""loginit warning, logexit warning, logdatabase error"" -Unattended -WarningsAsErrors -abslog=""/mnt/horde/FN+NC+PF/Sync/Engine/Programs/AutomationTool/Saved/Logs/UHT-UnrealEditor-Linux-Development.txt""", @"LogStreaming: Display: NotifyRegistrationEvent: Replay 112 entries", @"/mnt/horde/FN+NC+PF/Sync/Engine/Plugins/Experimental/DataInterfaceGraph/Source/DataInterfaceGraphUncookedOnly/Internal/DataInterfaceGraph_EditorData.h(91): Error: Do not specify struct property containing editor only properties inside an optional class.", ];
998 Объявляет — List<LogEvent> logEvents = Parse(lines);
999 Вызывает Assert.AreEqual(1, logEvents.Count)
1000 Вызывает CheckEventGroup(logEvents, 3, 1, LogLevel.Error, KnownLogEvents.Compiler)
1002 Объявляет — LogValue fileProperty = (LogValue)logEvents[0].GetProperty("file");
1003 Вызывает Assert.AreEqual(@"/mnt/horde/FN+NC+PF/Sync/Engine/Plugins/Experimental/DataInterfaceGraph/Source/DataInterfaceGraphUncookedOnly/Internal/DataInterfaceGraph_EditorData.h", fileProperty.Text)
1004 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
```

<a id="sym-14941"></a>

## UhtErrorMatcher2

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 1008 · method

```
UhtErrorMatcher2()
```

AST · строки 1008–1028

```
1010 Объявляет — string[] lines = [ @"Parsing headers for UnrealEditor", @"  Running Internal UnrealHeaderTool UnrealEditor /Users/build/Build/U5M+Inc/Sync/Engine/Intermediate/Build/Mac/x86_64/UnrealEditor/Debug/UnrealEditor.uhtmanifest -WarningsAsErrors", @"/Users/build/Build/U5M+Inc/Sync/Engine/Restricted/NotForLicensees/Plugins/Compositor/Source/Compositor/Public/Assets/Composite.h(88): Error: Native pointer usage in member declaration detected [[[UComposite*]]].  This is disallowed for the target/module, consider TObjectPtr as an alternative.", @"/Users/build/Build/U5M+Inc/Sync/Engine/Restricted/NotForLicensees/Plugins/Compositor/Source/Compositor/Public/Components/CompositeCaptureComponent2D.h(53): Error: Native pointer usage in member declaration detected [[[APlayerCameraManager*]]].  This is disallowed for the target/module, consider TObjectPtr as an alternative.", @"/Users/build/Build/U5M+Inc/Sync/Engine/Restricted/NotForLicensees/Plugins/Compositor/Source/Compositor/Public/Assets/Composite.h(92): Error: Native pointer usage in member declaration detected [[[UComposite*]]].  This is disallowed for the target/module, consider TObjectPtr as an alternative.", ];
1019 Объявляет — List<LogEvent> logEvents = Parse(lines);
1020 Вызывает Assert.AreEqual(3, logEvents.Count)
1021 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 2, 1, LogLevel.Error, KnownLogEvents.Compiler)
1022 Вызывает CheckEventGroup(logEvents.Slice(1, 1), 3, 1, LogLevel.Error, KnownLogEvents.Compiler)
1023 Вызывает CheckEventGroup(logEvents.Slice(2, 1), 4, 1, LogLevel.Error, KnownLogEvents.Compiler)
1025 Объявляет — LogValue fileProperty = (LogValue)logEvents[0].GetProperty("file");
1026 Вызывает Assert.AreEqual(@"/Users/build/Build/U5M+Inc/Sync/Engine/Restricted/NotForLicensees/Plugins/Compositor/Source/Compositor/Public/Assets/Composite.h", fileProperty.Text)
1027 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
```

<a id="sym-14942"></a>

## VerseErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 1031 · method

```
VerseErrorMatcher()
```

AST · строки 1031–1045

```
1033 Объявляет — string[] lines = [ @"C:/Horde/TestGame/Plugins/TestPlugin/Test.verse(9,9, 9,43): Verse compiler error V3587: Something went wrong" ];
1038 Объявляет — List<LogEvent> logEvents = Parse(lines);
1039 Вызывает Assert.AreEqual(1, logEvents.Count)
1040 Вызывает CheckEventGroup(logEvents, 0, 1, LogLevel.Error, KnownLogEvents.Compiler)
1042 Объявляет — LogValue fileProperty = (LogValue)logEvents[0].GetProperty("file");
1043 Вызывает Assert.AreEqual(@"C:/Horde/TestGame/Plugins/TestPlugin/Test.verse", fileProperty.Text)
1044 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
```

<a id="sym-14943"></a>

## VerseInEngineErrorMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 1048 · method

```
VerseInEngineErrorMatcher()
```

AST · строки 1048–1066

```
1050 Объявляет — string[] lines = [ @"LogSolarisIde: Error: C:/Horde/Foo/Plugins/VerseAI/CompanionAI/Source/CompanionAI/Verse/CompanionAI.verse(651,46, 651,64): Script error 3506: Unknown identifier `sphere_draw_params`." ];
1055 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
1056 Вызывает Assert.AreEqual(1, logEvents.Count)
1057 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Error, KnownLogEvents.Compiler)
1059 Объявляет — LogEvent logEvent = logEvents[0];
1060 Вызывает Assert.AreEqual("3506", logEvent.GetProperty("code").ToString())
1061 Вызывает Assert.AreEqual(LogLevel.Error, logEvent.Level)
1063 Объявляет — LogValue fileProperty = logEvents[0].GetProperty<LogValue>("file");
1064 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
1065 Вызывает Assert.AreEqual(@"C:/Horde/Foo/Plugins/VerseAI/CompanionAI/Source/CompanionAI/Verse/CompanionAI.verse", fileProperty.Text)
```

<a id="sym-14944"></a>

## VerseInEngineWarningMatcher

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 1069 · method

```
VerseInEngineWarningMatcher()
```

AST · строки 1069–1087

```
1071 Объявляет — string[] lines = [ @"LogSolarisIde: Warning: C:/Horde/Plugins/PlayerProfileManager.verse(78,31, 84,14): Script Warning 2011: This expression can fail, but the meaning of failure in the right operand of 'set ... = ...' will change in a future version of Verse." ];
1076 Объявляет — List<LogEvent> logEvents = Parse(String.Join("\n", lines));
1077 Вызывает Assert.AreEqual(1, logEvents.Count)
1078 Вызывает CheckEventGroup(logEvents.Slice(0, 1), 0, 1, LogLevel.Warning, KnownLogEvents.Compiler)
1080 Объявляет — LogEvent logEvent = logEvents[0];
1081 Вызывает Assert.AreEqual("2011", logEvent.GetProperty("code").ToString())
1082 Вызывает Assert.AreEqual(LogLevel.Warning, logEvent.Level)
1084 Объявляет — LogValue fileProperty = logEvents[0].GetProperty<LogValue>("file");
1085 Вызывает Assert.AreEqual(LogValueType.SourceFile, fileProperty.Type)
1086 Вызывает Assert.AreEqual(@"C:/Horde/Plugins/PlayerProfileManager.verse", fileProperty.Text)
```

<a id="sym-14945"></a>

## Parse

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 1089 · method

```
Parse(IEnumerable<string> lines)
```

AST · строки 1089–1092

```
1091 Возвращает Parse(String.Join("\n", lines))
```

<a id="sym-14946"></a>

## Parse

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 1094 · method

```
Parse(string text)
```

AST · строки 1094–1117

```
1096 Объявляет — byte[] textBytes = Encoding.UTF8.GetBytes(text);
1098 Объявляет — Random generator = new(0);
1100 Объявляет — LoggerCapture logger = new();
1102 Область использования — using (LogEventParser parser = new(logger))
1104   Вызывает parser.AddMatchers(LogMatcherCollections.UBTMatchers)
1106   Вызывает logger.Reset()
1108   Объявляет — int pos = 0;
1109   Цикл с условием — while (pos < textBytes.Length)
1111     Объявляет — int len = Math.Min((int)(generator.NextDouble() * 256), textBytes.Length - pos);
1112     Вызывает parser.WriteData(textBytes.AsMemory(pos, len))
1113     Обновляет pos операцией += с len
1116 Возвращает logger._events
```

<a id="sym-14947"></a>

## CheckEventGroup

Source/Programs/Shared/EpicGames.LogMatchers.Tests/UBTLogEventParserTests.cs, строка 1119 · method

```
CheckEventGroup(IEnumerable<LogEvent> logEvents, int index, int count, LogLevel level, EventId eventId = default)
```

AST · строки 1119–1134

```
1121 Объявляет — IEnumerator<LogEvent> enumerator = logEvents.GetEnumerator();
1122 Цикл — for (int idx = 0; idx < count; idx++)
1124   Вызывает Assert.IsTrue(enumerator.MoveNext())
1126   Объявляет — LogEvent logEvent = enumerator.Current;
1127   Вызывает Assert.AreEqual(level, logEvent.Level)
1128   Вызывает Assert.AreEqual(eventId, logEvent.Id)
1129   Вызывает Assert.AreEqual(idx, logEvent.LineIndex)
1130   Вызывает Assert.AreEqual(count, logEvent.LineCount)
1131   Вызывает Assert.AreEqual(index + idx, logEvent.GetProperty(LogLine))
1133 Вызывает Assert.IsFalse(enumerator.MoveNext())
```

<a id="sym-14948"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 84 · method

```
Match(ILogCursor input)
```

AST · строки 84–197

```
87 Объявляет — int maxOffset = 0;
88 Если input.IsMatch(maxOffset, s_baseFilePattern)
90   Операция — maxOffset++
92 Цикл с условием — while (input.IsMatch(maxOffset, s_preludePattern))
94   Операция — maxOffset++
99 Если input.IsMatch(maxOffset, s_errorWarningPattern)
102   Объявляет — LogEventBuilder builder = new(input);
103   Цикл — for (int idx = 0; idx < maxOffset; idx++)
105     Объявляет — Match? fileMatch;
106     Если builder.Current.TryMatch(s_preludeFilePattern, out fileMatch)
108       Вызывает builder.AnnotateSourceFile(fileMatch.Groups["file"], DefaultSourceFileBaseDir)
110     Вызывает builder.MoveNext()
114   Объявляет — LogEventMatch? eventMatch;
115   Если TryMatchVisualCppEvent(builder, out eventMatch)
117     Объявляет — LogEvent newEvent = eventMatch!.Events[eventMatch.Events.Count - 1];
120     Объявляет — LogValue? code;
121     Если newEvent.Properties != null && newEvent.TryGetProperty("code", out code) && code.Text.Equals("C2220", StringComparison.Ordinal)
123       Объявляет — ILogCursor nextCursor = builder.Next;
124       Цикл с условием — while (nextCursor.CurrentLine != null)
126         Объявляет — LogEventBuilder nextBuilder = new(nextCursor);
128         Объявляет — LogEventMatch? nextMatch;
129         Если !TryMatchVisualCppEvent(nextBuilder, out nextMatch)
131           Выходит из ближайшего цикла или switch — break;
133         Перебор — foreach (LogEvent matchEvent in nextMatch.Events)
135           Записывает в matchEvent.Level значение LogLevel.Error
137         Вызывает eventMatch.Events.AddRange(nextMatch.Events)
139         Записывает в nextCursor значение nextBuilder.Next
142     Возвращает eventMatch
146   Объявляет — Match? match;
147   Если (builder.Current.TryMatch(s_clangDiagnosticPattern, out match) || builder.Current.TryMatch(s_llvmDiagnosticPattern, out match)) && IsSourceFile(match)
150     Объявляет — LogLevel level = GetLogLevelFromSeverity(match);
152     Вызывает builder.AnnotateSourceFile(match.Groups["file"], DefaultSourceFileBaseDir)
153     Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
154     Вызывает builder.TryAnnotate(match.Groups["line"], LogEventMarkup.LineNumber)
155     Вызывает builder.TryAnnotate(match.Groups["column"], LogEventMarkup.ColumnNumber)
157     Цикл — for (; ; )
159       Вызывает SkipClangMarker(builder)
161       Если !(builder.Next.TryMatch(s_clangNotePattern, out match) || builder.Next.TryMatch(s_llvmNotePattern, out match))
164         Выходит из ближайшего цикла или switch — break;
167       Вызывает builder.MoveNext()
169       Объявляет — Group fileGroup = match.Groups["file"];
170       Если fileGroup.Success
172         Вызывает builder.AnnotateSourceFile(fileGroup, DefaultSourceFileBaseDir)
173         Вызывает builder.TryAnnotate(match.Groups["line"], LogEventMarkup.LineNumber)
177     Возвращает builder.ToMatch(LogEventPriority.High, level, KnownLogEvents.Compiler)
181   Если TryMatchXcodeCppEvent(builder, out eventMatch)
183     Возвращает eventMatch
186 Иначе
186   Если input.IsMatch(s_xcodeIDEWatchExtensionPattern)
188     Объявляет — LogEventBuilder builder = new(input);
189     Возвращает builder.ToMatch(LogEventPriority.Normal, LogLevel.Information, KnownLogEvents.Systemic_XCode)
191   Иначе
191     Если input.IsMatch(s_scriptCompilePattern)
193       Объявляет — LogEventBuilder builder = new(input);
194       Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Compiler_Summary)
196 Возвращает null
```

<a id="sym-14949"></a>

## TryMatchXcodeCppEvent

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 203 · method

```
TryMatchXcodeCppEvent(LogEventBuilder builder, [NotNullWhen(true)] out LogEventMatch? outEvent)
```

AST · строки 203–244

```
205 Объявляет — Match? match;
207 Если builder.Current.TryMatch(s_xcodeProjectErrorPattern, out match)
209   Объявляет — LogLevel level = GetLogLevelFromSeverity(match);
210   Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
211   Вызывает builder.AnnotateSourceFile(match.Groups["file"], null)
212   Записывает в outEvent значение builder.ToMatch(LogEventPriority.High, level, KnownLogEvents.Systemic_XCode)
213   Возвращает true
216 Если builder.Current.TryMatch(s_xcodeRebuildPCHPattern, out match)
218   Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
219   Вызывает builder.AnnotateSourceFile(match.Groups["pch"], null)
220   Записывает в outEvent значение builder.ToMatch(LogEventPriority.Highest, LogLevel.Error, KnownLogEvents.Compiler)
221   Возвращает true
224 Если builder.Current.Contains("was built for newer macOS version")
226   Записывает в outEvent значение builder.ToMatch(LogEventPriority.Highest, LogLevel.Information, KnownLogEvents.Systemic_XCode)
227   Возвращает true
231 Если builder.Current.IsMatch(s_tempLibpvxMacLoadCmdPattern)
233   Записывает в outEvent значение builder.ToMatch(LogEventPriority.Highest, LogLevel.Information, KnownLogEvents.Systemic_XCode)
234   Возвращает true
236 Если builder.Current.IsMatch(s_tempXCodeDupLibrariesPattern)
238   Записывает в outEvent значение builder.ToMatch(LogEventPriority.Highest, LogLevel.Information, KnownLogEvents.Systemic_XCode)
239   Возвращает true
242 Записывает в outEvent значение null
243 Возвращает false
```

<a id="sym-14950"></a>

## TryMatchVisualCppEvent

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 250 · method

```
TryMatchVisualCppEvent(LogEventBuilder builder, [NotNullWhen(true)] out LogEventMatch? outEvent)
```

AST · строки 250–345

```
252 Объявляет — Match? match;
253 Если !builder.Current.TryMatch(s_msvcPattern, out match) || !IsSourceFile(match)
255   Записывает в outEvent значение null
256   Возвращает false
259 Объявляет — LogLevel level = GetLogLevelFromSeverity(match);
260 Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
262 Объявляет — string sourceFileBaseDir = DefaultSourceFileBaseDir;
264 Объявляет — Group codeGroup = match.Groups["code"];
265 Если codeGroup.Success
267   Вызывает builder.Annotate(codeGroup, LogEventMarkup.ErrorCode)
269   Если codeGroup.Value.StartsWith("CS", StringComparison.Ordinal)
271     Объявляет — Match? projectMatch;
272     Если builder.Current.TryMatch(s_projectPattern, out projectMatch)
274       Вызывает builder.AnnotateSourceFile(projectMatch.Groups[1], "")
275       Записывает в sourceFileBaseDir значение GetPlatformAgnosticDirectoryName(projectMatch.Groups[1].Value) ?? sourceFileBaseDir
278   Иначе
278     Если codeGroup.Value.StartsWith("MSB", StringComparison.Ordinal)
280       Если codeGroup.Value.Equals("MSB3026", StringComparison.Ordinal)
282         Записывает в outEvent значение builder.ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.Systemic_MSBuild)
283         Возвращает true
286       Объявляет — Match? projectMatch;
287       Если builder.Current.TryMatch(s_projectPattern, out projectMatch)
289         Вызывает builder.AnnotateSourceFile(projectMatch.Groups[1], "")
290         Записывает в outEvent значение builder.ToMatch(LogEventPriority.High, level, KnownLogEvents.MSBuild)
291         Возвращает true
294     Иначе
294       Если codeGroup.Value.StartsWith('C')
296         Если codeGroup.Value.Equals("C1060", StringComparison.Ordinal)
298           Записывает в outEvent значение builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Systemic_MSBuild)
299           Возвращает true
304 Вызывает builder.AnnotateSourceFile(match.Groups["file"], sourceFileBaseDir)
305 Вызывает builder.TryAnnotate(match.Groups["line"], LogEventMarkup.LineNumber)
306 Вызывает builder.TryAnnotate(match.Groups["column"], LogEventMarkup.ColumnNumber)
307 Вызывает builder.TryAnnotate(match.Groups["maxline"], LogEventMarkup.LineNumber)
308 Вызывает builder.TryAnnotate(match.Groups["maxcolumn"], LogEventMarkup.ColumnNumber)
310 Объявляет — string indent = ExtractIndent(builder.Current.CurrentLine ?? String.Empty);
311 Объявляет — string nextIndent = indent + " ";
313 Цикл — for (; ; )
315   Цикл с условием — while (builder.Current.StartsWith(1, nextIndent) && !builder.Current.IsMatch(1, s_cscSummaryPattern) && !builder.Current.IsMatch(1, s_cscOutputPattern))
317     Вызывает builder.MoveNext()
321   Вызывает SkipClangMarker(builder)
323   Объявляет — int offset = 1;
324   Цикл с условием — while (builder.Current.IsMatch(offset, s_blankLinePattern))
326     Операция — offset++
328   Если !builder.Current.TryMatch(offset, s_msvcNotePattern, out match)
330     Выходит из ближайшего цикла или switch — break;
332   Вызывает builder.MoveNext(offset)
334   Объявляет — Group group = match.Groups["file"];
335   Если group.Success
337     Вызывает builder.AnnotateSourceFile(group, DefaultSourceFileBaseDir)
338     Вызывает builder.TryAnnotate(match.Groups["line"], LogEventMarkup.LineNumber)
339     Вызывает builder.AddProperty("note", true)
343 Записывает в outEvent значение builder.ToMatch(LogEventPriority.High, level, KnownLogEvents.Compiler)
344 Возвращает true
```

<a id="sym-14951"></a>

## SkipClangMarker

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 347 · method

```
SkipClangMarker(LogEventBuilder builder)
```

AST · строки 347–361

```
349 Объявляет — Match? match;
350 Если builder.Current.TryMatch(2, s_clangMarkerPattern, out match)
352   Объявляет — string indent = match.Groups[1].Value;
354   Объявляет — int length = 2;
355   Если indent.Length > 0 && builder.Current.TryGetLine(3, out string? suggestLine) && suggestLine.Length > indent.Length && suggestLine.StartsWith(indent, StringComparison.Ordinal) && !Char.IsWhiteSpace(suggestLine[indent.Length])
357     Операция — length++
359   Вызывает builder.MoveNext(length)
```

<a id="sym-14952"></a>

## GetPlatformAgnosticDirectoryName

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 363 · method

```
GetPlatformAgnosticDirectoryName(string fileName)
```

AST · строки 363–374

```
365 Объявляет — int index = fileName.LastIndexOfAny(['/', '\\']);
366 Если index == -1
368   Возвращает null
371 Иначе
372   Возвращает fileName[..index]
```

<a id="sym-14953"></a>

## IsSourceFile

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 376 · method

```
IsSourceFile(Match match)
```

AST · строки 376–391

```
378 Объявляет — Group group = match.Groups["file"];
379 Если !group.Success
381   Возвращает false
384 Объявляет — string text = group.Value;
385 Если s_invalidExtensions.Any(x => text.EndsWith(x, StringComparison.OrdinalIgnoreCase))
387   Возвращает false
390 Возвращает true
```

<a id="sym-14954"></a>

## GetLogLevelFromSeverity

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 393 · method

```
GetLogLevelFromSeverity(Match match)
```

AST · строки 393–404

```
395 Объявляет — string severity = match.Groups["severity"].Value;
396 Если severity.Equals("warning", StringComparison.OrdinalIgnoreCase)
398   Возвращает LogLevel.Warning
401 Иначе
402   Возвращает LogLevel.Error
```

<a id="sym-14955"></a>

## ExtractIndent

Source/Programs/Shared/EpicGames.LogMatchers/CompileEventMatcher.cs, строка 406 · method

```
ExtractIndent(string line)
```

AST · строки 406–414

```
408 Объявляет — int length = 0;
409 Цикл с условием — while (length < line.Length && line[length] == ' ')
411   Операция — length++
413 Возвращает new string(' ', length)
```

<a id="sym-14956"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/ContentEventMatcher.cs, строка 27 · method

```
Match(ILogCursor input)
```

AST · строки 27–46

```
31 Если input.IsMatch(s_errorWarningPattern)
33   Объявляет — Match? match = s_pattern.Match(input.CurrentLine!);
34   Если match.Success
36     Объявляет — LogEventBuilder builder = new(input);
37     Вызывает builder.Annotate(match.Groups["channel"], LogEventMarkup.Channel)
38     Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
39     Вызывает builder.AnnotateAsset(match.Groups["asset"])
40     Вызывает builder.Annotate(match.Groups["message"], LogEventMarkup.Message)
42     Возвращает builder.ToMatchWithHangingLines(LogEventPriority.AboveNormal, GetLogLevelFromSeverity(match), KnownLogEvents.Engine_AssetLog)
45 Возвращает null
```

<a id="sym-14957"></a>

## GetLogLevelFromSeverity

Source/Programs/Shared/EpicGames.LogMatchers/ContentEventMatcher.cs, строка 48 · method

```
GetLogLevelFromSeverity(Match match)
```

AST · строки 48–59

```
50 Объявляет — string severity = match.Groups["severity"].Value;
51 Если severity.Equals("Warning:", StringComparison.Ordinal)
53   Возвращает LogLevel.Warning
56 Иначе
57   Возвращает LogLevel.Error
```

<a id="sym-14958"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/CrashEventMatcher.cs, строка 20 · method

```
Match(ILogCursor cursor)
```

AST · строки 20–69

```
22 Если cursor.Contains("begin: stack for UAT")
24   Объявляет — LogEventBuilder builder = new(cursor);
25   Цикл — for (int count = 0; count < 200; count++)
27     Если builder.Next.CurrentLine == null
29       Выходит из ближайшего цикла или switch — break;
31     Вызывает builder.MoveNext()
32     Если builder.Current.Contains("end: stack for UAT")
34       Возвращает builder.ToMatch(LogEventPriority.BelowNormal, GetLogLevel(cursor), KnownLogEvents.Engine_Crash)
39   Возвращает builder.ToMatch(LogEventPriority.BelowNormal, GetLogLevel(cursor), KnownLogEvents.Engine_Crash, isComplete: false)
41 Если cursor.IsMatch(s_appErrorPattern)
43   Объявляет — LogEventBuilder builder = new(cursor);
44   Возвращает builder.ToMatch(LogEventPriority.Normal, LogLevel.Error, KnownLogEvents.Engine_AppError)
46 Если cursor.IsMatch(s_assertionFailedPattern)
48   Объявляет — LogEventBuilder builder = new(cursor);
49   Возвращает builder.ToMatch(LogEventPriority.Normal, LogLevel.Error, KnownLogEvents.Engine_AssertionFailed)
51 Если cursor.Contains("AutomationTool: Stack:")
53   Объявляет — LogEventBuilder builder = new(cursor);
54   Цикл с условием — while (builder.Current.Contains(1, "AutomationTool: Stack:"))
56     Вызывает builder.MoveNext()
58   Возвращает builder.ToMatch(LogEventPriority.Low, LogLevel.Error, KnownLogEvents.AutomationTool_Crash)
61 Объявляет — Match? match;
62 Если cursor.TryMatch(s_exitCodePattern, out match)
64   Объявляет — LogEventBuilder builder = new(cursor);
65   Вызывает builder.Annotate("exitCode", match.Groups[1])
66   Возвращает builder.ToMatch(LogEventPriority.Low, LogLevel.Error, KnownLogEvents.AutomationTool_CrashExitCode)
68 Возвращает null
```

<a id="sym-14959"></a>

## GetLogLevel

Source/Programs/Shared/EpicGames.LogMatchers/CrashEventMatcher.cs, строка 74 · method

```
GetLogLevel(ILogCursor cursor)
```

AST · строки 74–88

```
76 Если cursor.IsMatch(0, s_errorPattern)
78   Возвращает LogLevel.Error
80 Иначе
80   Если cursor.IsMatch(0, s_warningPattern)
82     Возвращает LogLevel.Warning
85   Иначе
86     Возвращает LogLevel.Information
```

<a id="sym-14960"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/DockerEventMatcher.cs, строка 18 · method

```
Match(ILogCursor cursor)
```

AST · строки 18–31

```
20 Если cursor.IsMatch(s_noSpacePattern)
22   Объявляет — LogEventBuilder builder = new(cursor);
23   Возвращает builder.ToMatch(LogEventPriority.Normal, LogLevel.Error, KnownLogEvents.Systemic_OutOfDiskSpace)
25 Если cursor.IsMatch(s_updateAlternativesPattern)
27   Объявляет — LogEventBuilder builder = new(cursor);
28   Возвращает builder.ToMatch(LogEventPriority.Normal, LogLevel.Information, KnownLogEvents.Systemic_Docker)
30 Возвращает null
```

<a id="sym-14961"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/ExceptionEventMatcher.cs, строка 18 · method

```
Match(ILogCursor cursor)
```

AST · строки 18–30

```
20 Если cursor.IsMatch(s_pattern)
22   Объявляет — LogEventBuilder builder = new(cursor);
23   Цикл с условием — while (builder.Current.IsMatch(1, s_atPattern))
25     Вызывает builder.MoveNext()
27   Возвращает builder.ToMatch(LogEventPriority.Low, LogLevel.Error, KnownLogEvents.Exception)
29 Возвращает null
```

<a id="sym-14962"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/ExitCodeEventMatcher.cs, строка 20 · method

```
Match(ILogCursor cursor)
```

AST · строки 20–42

```
22 Объявляет — int numLines = 0;
23 Цикл — for (; ; )
25   Если cursor.IsMatch(numLines, s_pattern)
27     Операция — numLines++
30   Иначе
31     Выходит из ближайшего цикла или switch — break;
35 Если numLines > 0
37   Объявляет — LogEventBuilder builder = new(cursor);
38   Вызывает builder.MoveNext(numLines - 1)
39   Возвращает builder.ToMatch(LogEventPriority.Low, LogLevel.Error, KnownLogEvents.ExitCode)
41 Возвращает null
```

<a id="sym-14963"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/GenericEventMatcher.cs, строка 25 · method

```
Match(ILogCursor cursor)
```

AST · строки 25–48

```
27 Объявляет — Match? match;
28 Если cursor.TryMatch(s_fatalPattern, out _)
30   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Low, LogLevel.Error, KnownLogEvents.Generic)
32 Если cursor.TryMatch(s_warningErrorPattern, out match)
35   Объявляет — LogLevel level = LogLevel.Error;
36   Если match.Groups[1].Value.Equals("WARNING", StringComparison.OrdinalIgnoreCase)
38     Записывает в level значение LogLevel.Warning
41   Возвращает new LogEventBuilder(cursor).ToMatchWithHangingLines(LogEventPriority.Lowest, level, KnownLogEvents.Generic)
43 Если cursor.IsMatch(s_errorPattern)
45   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Lowest, LogLevel.Error, KnownLogEvents.Generic)
47 Возвращает null
```

<a id="sym-14964"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/GradleEventMatcher.cs, строка 18 · method

```
Match(ILogCursor cursor)
```

AST · строки 18–49

```
20 Если cursor.IsMatch(s_failurePattern)
22   Объявляет — int maxOffset = 1;
23   Цикл — for (; ; )
25     Объявляет — int newMaxOffset = maxOffset;
26     Цикл с условием — while (cursor.IsMatch(newMaxOffset, s_blankPattern))
28       Операция — newMaxOffset++
31     Объявляет — Match? match;
32     Если !cursor.TryMatch(newMaxOffset, s_indentPattern, out match)
34       Выходит из ближайшего цикла или switch — break;
36     Записывает в maxOffset значение newMaxOffset + 1
38     Цикл с условием — while (cursor.IsMatch(maxOffset, new Regex($"^{match.Groups[1].Value}")))
40       Операция — maxOffset++
44   Объявляет — LogEventBuilder builder = new(cursor, maxOffset);
45   Возвращает builder.ToMatch(LogEventPriority.Normal, LogLevel.Error, KnownLogEvents.AutomationTool)
48 Возвращает null
```

<a id="sym-14965"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/LinkEventMatcher.cs, строка 40 · method

```
Match(ILogCursor cursor)
```

AST · строки 40–166

```
42 Если cursor.IsMatch(s_ignoredLinkWarningPattern)
44   Объявляет — LogEventBuilder builder = new(cursor);
45   Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.Linker)
48 Объявляет — int lineCount = 0;
49 Объявляет — bool isError = false;
50 Объявляет — bool isWarning = false;
51 Цикл с условием — while (cursor.IsMatch(lineCount, s_undefinedReferencePattern))
53   Обновляет isError операцией |= с cursor.Contains(lineCount, "error:")
54   Обновляет isWarning операцией |= с cursor.Contains(lineCount, "warning:")
55   Операция — lineCount++
57 Если lineCount > 0
59   Объявляет — LogEventBuilder builder = new(cursor);
61   Объявляет — bool hasSymbol = AddSymbolMarkupForLine(builder);
62   Цикл — for (int idx = 1; idx < lineCount; idx++)
64     Вызывает builder.MoveNext()
65     Обновляет hasSymbol операцией |= с AddSymbolMarkupForLine(builder)
67   Цикл — for (; ; )
69     Если builder.Next.Contains("ld:")
71       Выходит из ближайшего цикла или switch — break;
73     Иначе
73       Если builder.Next.Contains("error:")
75         Записывает в isError значение true
77       Иначе
77         Если builder.Next.Contains("warning:")
79           Записывает в isWarning значение true
82         Иначе
83           Выходит из ближайшего цикла или switch — break;
86     Обновляет hasSymbol операцией |= с AddSymbolMarkupForLine(builder)
87     Вызывает builder.MoveNext()
90   Объявляет — LogLevel level = (isError || !isWarning) ? LogLevel.Error : LogLevel.Warning;
91   Объявляет — EventId eventId = hasSymbol ? KnownLogEvents.Linker_UndefinedSymbol : KnownLogEvents.Linker;
92   Возвращает builder.ToMatch(LogEventPriority.Normal, level, eventId)
95 Объявляет — Match? match;
96 Если cursor.TryMatch(s_undefinedSymbolsForArchPattern, out match)
98   Объявляет — LogEventBuilder builder = new(cursor);
99   Вызывает AddSymbolMarkupForLine(builder)
101   Объявляет — string prefix = $"^(?<prefix>{match.Groups[1].Value}\\s+)";
102   Цикл с условием — while (builder.Next.TryMatch(new Regex(prefix + @"""(?<symbol>[^""]+)"""), out match))
104     Объявляет — string nextPrefix = $"^{match.Groups["prefix"].Value}\\s+";
106     Вызывает builder.MoveNext()
107     Вызывает builder.AnnotateSymbol(match.Groups["symbol"])
109     Цикл с условием — while (builder.Next.TryMatch(new Regex(nextPrefix + "(?<symbol>[^ ].*) in "), out match))
111       Вызывает builder.MoveNext()
112       Вызывает builder.AnnotateSymbol(match.Groups["symbol"])
116   Цикл с условием — while (builder.Next.IsMatch(s_ldClangPattern))
118     Вызывает builder.MoveNext()
121   Возвращает builder.ToMatch(LogEventPriority.Normal, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
123 Если cursor.TryMatch(s_microsoftErrorPattern, out match)
125   Объявляет — LogEventBuilder builder = new(cursor);
126   Вызывает AddSymbolMarkupForLine(builder)
128   Объявляет — Group codeGroup = match.Groups["code"];
129   Вызывает builder.Annotate(codeGroup, LogEventMarkup.ErrorCode)
131   Если codeGroup.Value.Equals("LNK2001", StringComparison.Ordinal) || codeGroup.Value.Equals("LNK2019", StringComparison.Ordinal)
133     Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Linker_UndefinedSymbol)
135   Иначе
135     Если codeGroup.Value.Equals("LNK2005", StringComparison.Ordinal) || codeGroup.Value.Equals("LNK4022", StringComparison.Ordinal)
137       Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Linker_DuplicateSymbol)
140     Иначе
141       Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Linker)
144 Если cursor.TryMatch(s_ldMultiplyDefinedPattern, out match)
146   Объявляет — LogEventBuilder builder = new(cursor);
147   Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
148   Вызывает builder.AnnotateSymbol(match.Groups["symbol"])
150   Цикл с условием — while (builder.Current.IsMatch(1, s_ldMultiplyDefinedInfoPattern))
152     Вызывает builder.MoveNext()
155   Возвращает builder.ToMatch(LogEventPriority.Highest, LogLevel.Error, KnownLogEvents.Linker_DuplicateSymbol)
157 Если cursor.TryMatch(s_ldClangErrorPattern, out match)
159   Объявляет — LogEventBuilder builder = new(cursor);
160   Вызывает builder.Annotate(match.Groups["error"], LogEventMarkup.Message)
162   Возвращает builder.ToMatch(LogEventPriority.Highest, LogLevel.Error, KnownLogEvents.Linker)
165 Возвращает null
```

<a id="sym-14966"></a>

## AddSymbolMarkupForLine

Source/Programs/Shared/EpicGames.LogMatchers/LinkEventMatcher.cs, строка 168 · method

```
AddSymbolMarkupForLine(LogEventBuilder builder)
```

AST · строки 168–231

```
170 Объявляет — bool hasSymbols = false;
172 Объявляет — string? message = builder.Current.CurrentLine;
173 Если message == null
175   Возвращает false
181 Объявляет — Match symbolMatch = Regex.Match(message, "^  \"(?<symbol>.+)\"");
182 Если symbolMatch.Success
184   Вызывает builder.AnnotateSymbol(symbolMatch.Groups[1])
185   Записывает в hasSymbols значение true
190 Объявляет — Match undefinedReference = Regex.Match(message, ": undefined reference to [`'](?<symbol>[^`']+)");
191 Если undefinedReference.Success
193   Вызывает builder.AnnotateSymbol(undefinedReference.Groups[1])
194   Записывает в hasSymbols значение true
199 Объявляет — Match lldMatch = Regex.Match(message, "error: undefined symbol:\\s*(?<symbol>.+)");
200 Если lldMatch.Success
202   Вызывает builder.AnnotateSymbol(lldMatch.Groups[1])
203   Записывает в hasSymbols значение true
208 Объявляет — Match linkMatch = Regex.Match(message, ": reference to undefined symbol [`'](?<symbol>[^`']+)");
209 Если linkMatch.Success
211   Вызывает builder.AnnotateSymbol(linkMatch.Groups[1])
212   Записывает в hasSymbols значение true
214 Объявляет — Match linkMultipleMatch = Regex.Match(message, @": (?<symbol>[^\s]+) already defined in");
215 Если linkMultipleMatch.Success
217   Вызывает builder.AnnotateSymbol(linkMultipleMatch.Groups[1])
218   Записывает в hasSymbols значение true
223 Объявляет — Match microsoftMatch = Regex.Match(message, " symbol \"(?<symbol>[^\"]*)\"");
224 Если microsoftMatch.Success
226   Вызывает builder.AnnotateSymbol(microsoftMatch.Groups[1])
227   Записывает в hasSymbols значение true
230 Возвращает hasSymbols
```

<a id="sym-14967"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/LocalizationEventMatcher.cs, строка 26 · method

```
Match(ILogCursor input)
```

AST · строки 26–50

```
28 Объявляет — Match? match;
29 Если input.TryMatch(s_pattern, out match)
31   Объявляет — LogLevel level = match.Groups["severity"].Value switch { "Error" => LogLevel.Error, "Warning" => LogLevel.Warning, _ => LogLevel.Information, };
38   Объявляет — LogEventBuilder builder = new(input);
39   Вызывает Annotate(builder, match)
41   Если builder.IsNextLineAligned() && builder.Next.TryMatch(s_pattern, out match) && builder.Next.IsMatch(s_trailingPattern)
43     Вызывает builder.MoveNext()
44     Вызывает Annotate(builder, match)
47   Возвращает builder.ToMatch(LogEventPriority.High, level, KnownLogEvents.Engine_Localization)
49 Возвращает null
```

<a id="sym-14968"></a>

## Annotate

Source/Programs/Shared/EpicGames.LogMatchers/LocalizationEventMatcher.cs, строка 52 · method

```
Annotate(LogEventBuilder builder, Match match)
```

AST · строки 52–58

```
54 Вызывает builder.Annotate(match.Groups["channel"], LogEventMarkup.Channel)
55 Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
56 Вызывает builder.AnnotateSourceFile(match.Groups["file"], "Engine")
57 Вызывает builder.Annotate(match.Groups["line"], LogEventMarkup.LineNumber)
```

<a id="sym-14969"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/LogChannelEventMatcher.cs, строка 37 · method

```
Match(ILogCursor input)
```

AST · строки 37–127

```
39 Если input.TryMatch(s_pattern, out Match? match)
41   Если input.Contains("There is not enough space on the disk.")
43     Возвращает new LogEventBuilder(input).ToMatch(LogEventPriority.Low, LogLevel.Error, KnownLogEvents.Systemic_OutOfDiskSpace)
46   Объявляет — LogEventBuilder builder = new(input);
47   Вызывает builder.Annotate(match.Groups["channel"], LogEventMarkup.Channel)
48   Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
50   Объявляет — LogLevel level = match.Groups["severity"].Value switch { "Error" => LogLevel.Error, "Warning" => LogLevel.Warning, _ => LogLevel.Information, };
58   Если s_crashHeader.IsMatch(input.CurrentLine ?? "")
60     Объявляет — int callstackOffset = -1;
61     Цикл — for (int i = 1; i <= 20; i++)
63       Если !input.TryGetLine(i, out string? line)
65         Выходит из ближайшего цикла или switch — break;
67       Если line.Contains("[Callstack]", System.StringComparison.Ordinal)
69         Записывает в callstackOffset значение i
70         Выходит из ближайшего цикла или switch — break;
74     Если callstackOffset > 0
76       Вызывает builder.AddProperty("Callstack", true)
80       Цикл — for (int j = 1; j < callstackOffset; j++)
82         Если input.TryGetLine(j, out string? intermediateLine)
84           Объявляет — Match assertMatch = s_assertPattern.Match(intermediateLine);
85           Если assertMatch.Success
87             Объявляет — string summary = $"{assertMatch.Groups["type"].Value}: {assertMatch.Groups["condition"].Value.Trim()} [{assertMatch.Groups["file"].Value}]";
88             Вызывает builder.AddProperty("CrashSummary", summary)
89             Выходит из ближайшего цикла или switch — break;
95       Вызывает builder.MoveNext(callstackOffset - 1)
96       Цикл с условием — while (builder.Next.IsMatch(s_callstackLine))
98         Вызывает builder.MoveNext()
100       Цикл с условием — while (builder.Next.IsMatch(s_blankChannelLine))
102         Вызывает builder.MoveNext()
104       Возвращает builder.ToMatch(LogEventPriority.Low, level, KnownLogEvents.Engine_LogChannel)
109   Если s_callstackLine.IsMatch(input.CurrentLine ?? "")
111     Вызывает builder.AddProperty("Callstack", true)
112     Цикл с условием — while (builder.Next.IsMatch(s_callstackLine))
114       Вызывает builder.MoveNext()
116     Цикл с условием — while (builder.Next.IsMatch(s_blankChannelLine))
118       Вызывает builder.MoveNext()
120     Возвращает builder.ToMatch(LogEventPriority.Low, level, KnownLogEvents.Engine_LogChannel)
123   Возвращает builder.ToMatchWithHangingLines(LogEventPriority.Low, level, KnownLogEvents.Engine_LogChannel)
126 Возвращает null
```

<a id="sym-14970"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/MicrosoftEventMatcher.cs, строка 23 · method

```
Match(ILogCursor cursor)
```

AST · строки 23–56

```
27 Объявляет — Match? match;
28 Если cursor.TryMatch(s_warningCodePattern, out match)
30   Объявляет — string prefix = cursor.CurrentLine!.Substring(0, match.Index);
32   Объявляет — Match fileOrToolMatch = s_fileOrToolPattern.Match(prefix);
33   Если fileOrToolMatch.Success
35     Объявляет — LogEventBuilder builder = new(cursor);
37     Объявляет — Match fileMatch = s_fileLinePattern.Match(fileOrToolMatch.Value);
38     Если fileMatch.Success
40       Вызывает builder.AnnotateSourceFile(fileMatch.Groups["file"], null)
41       Вызывает builder.Annotate(fileMatch.Groups["line"], LogEventMarkup.LineNumber)
42       Вызывает builder.TryAnnotate(fileMatch.Groups["column"])
45     Иначе
46       Вызывает builder.Annotate("tool", fileOrToolMatch.Groups[1], LogEventMarkup.ToolName)
49     Объявляет — Group severity = match.Groups["severity"];
50     Вызывает builder.Annotate(severity)
51     Вызывает builder.Annotate(match.Groups["code"])
52     Возвращает builder.ToMatch(LogEventPriority.Normal, severity.Value.Equals("error", StringComparison.OrdinalIgnoreCase) ? LogLevel.Error : LogLevel.Warning, KnownLogEvents.Microsoft)
55 Возвращает null
```

<a id="sym-14971"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/MsTestEventMatcher.cs, строка 14 · method

```
Match(ILogCursor cursor)
```

AST · строки 14–35

```
16 Если cursor.IsMatch(s_failedPattern)
18   Объявляет — int lineCount = 1;
19   Цикл с условием — while (cursor.IsMatch(lineCount, s_detailPattern) || cursor.IsHanging(lineCount, cursor.CurrentLine))
21     Операция — lineCount++
23   Цикл с условием — while (lineCount > 0 && cursor.IsBlank(lineCount - 1))
25     Операция — lineCount--
28   Если lineCount > 1
30     Объявляет — LogEventBuilder builder = new(cursor, lineCount);
31     Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.MSTest)
34 Возвращает null
```

<a id="sym-14972"></a>

## ConvertSanitizerNameToEventId

Source/Programs/Shared/EpicGames.LogMatchers/SanitizerEventMatcher.cs, строка 102 · method

```
ConvertSanitizerNameToEventId(string sanitizerName)
```

AST · строки 102–112

```
104 Выбор ветви — switch (sanitizerName)
105   Операция — { case "Thread": return KnownLogEvents.Sanitizer_Thread; case "Address": return KnownLogEvents.Sanitizer_Address; case "RaceDetector": return KnownLogEvents.Sanitizer_RaceDetector; }
111 Возвращает KnownLogEvents.Sanitizer
```

<a id="sym-14973"></a>

## ConvertReportLevel

Source/Programs/Shared/EpicGames.LogMatchers/SanitizerEventMatcher.cs, строка 119 · method

```
ConvertReportLevel(string reportLevel)
```

AST · строки 119–127

```
121 Выбор ветви — switch (reportLevel)
122   Операция — { case "WARNING": return LogLevel.Warning; case "ERROR": return LogLevel.Error; }
126 Возвращает LogLevel.Error
```

<a id="sym-14974"></a>

## AddPropertyAndReplace

Source/Programs/Shared/EpicGames.LogMatchers/SanitizerEventMatcher.cs, строка 137 · method

```
AddPropertyAndReplace(LogValue value, Group group, Dictionary<string, object> properties, ref string message, int offset = 0)
```

AST · строки 137–144

```
139 Объявляет — string key = value.Type.ToString();
140 Записывает в value.Text значение group.Value
141 Вызывает properties.Add(key, value)
142 Объявляет — int index = group.Index + offset;
143 Записывает в message значение $"{message.Substring(0, index)}{{{key}}}{message.Substring(index + group.Length)}"
```

<a id="sym-14975"></a>

## AddSanitizerSummaryProperties

Source/Programs/Shared/EpicGames.LogMatchers/SanitizerEventMatcher.cs, строка 153 · method

```
AddSanitizerSummaryProperties(ref string message, Dictionary<string, object> properties)
```

AST · строки 153–167

```
155 Объявляет — Match match = SummaryPattern.Match(message);
156 Если match.Success
158   Объявляет — int initialLength = message.Length;
159   Вызывает AddPropertyAndReplace(SanitizerIssueHandler.SanitizerName, match.Groups["SanitizerName"], properties, ref message)
160   Вызывает AddPropertyAndReplace(SanitizerIssueHandler.SummaryReason, match.Groups["SummaryReason"], properties, ref message, message.Length - initialLength)
161   Вызывает AddPropertyAndReplace(SanitizerIssueHandler.SummarySourceFile, match.Groups["SourceFile"], properties, ref message, message.Length - initialLength)
163   Возвращает true
166 Возвращает false
```

<a id="sym-14976"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/SanitizerEventMatcher.cs, строка 171 · method

```
Match(ILogCursor cursor)
```

AST · строки 171–260

```
173 Объявляет — bool bIsRaceDetectorTrace = false;
174 Объявляет — bool bFoundFirstRaceDetectorStackTrace = false;
176 Объявляет — Match? match;
177 Если cursor.TryMatch(ReportStartPattern, out _)
179   Объявляет — EventId sanitizerId = KnownLogEvents.Sanitizer;
180   Объявляет — LogLevel reportLevel = LogLevel.Information;
182   Объявляет — LogEventBuilder builder = new(cursor);
183   Вызывает builder.MoveNext()
185   Цикл с условием — while (builder.Current.CurrentLine != null)
187     Если bIsRaceDetectorTrace && builder.Current.TryMatch(RaceDetectorStackTracePattern, out match)
189       Если !bFoundFirstRaceDetectorStackTrace
191         Записывает в bFoundFirstRaceDetectorStackTrace значение true
192         Вызывает builder.Annotate("SummarySourceFile", match.Groups["SourceFile"], SanitizerIssueHandler.SummarySourceFile)
195       Тело цикла — do
197         Вызывает builder.AnnotateSymbol(match!.Groups["Symbol"])
198         Вызывает builder.AnnotateSourceFile(match.Groups["SourceFile"], "")
199         Вызывает builder.TryAnnotate(match.Groups["Line"], LogEventMarkup.LineNumber)
200         Вызывает builder.TryAnnotate(match.Groups["Address"], "")
202         Вызывает builder.MoveNext()
195       Условие продолжения — builder.Current.TryMatch(RaceDetectorStackTracePattern, out match)
205     Иначе
205       Если !bIsRaceDetectorTrace && builder.Current.TryMatch(StackTracePattern, out match)
207         Тело цикла — do
209           Вызывает builder.AnnotateSymbol(match!.Groups["Symbol"])
210           Вызывает builder.AnnotateSourceFile(match.Groups["SourceFile"], "")
211           Вызывает builder.TryAnnotate(match.Groups["Line"], LogEventMarkup.LineNumber)
212           Вызывает builder.TryAnnotate(match.Groups["Column"], LogEventMarkup.ColumnNumber)
213           Вызывает builder.TryAnnotate(match.Groups["Address"], "")
214           Вызывает builder.TryAnnotate(match.Groups["BuildId"], "")
216           Вызывает builder.MoveNext()
207         Условие продолжения — builder.Current.TryMatch(StackTracePattern, out match)
220       Иначе
221         Если builder.Current.TryMatch(ReportLevelPattern, out match)
223           Записывает в sanitizerId значение ConvertSanitizerNameToEventId(match.Groups["SanitizerName"].Value)
224           Записывает в reportLevel значение ConvertReportLevel(match.Groups["ReportLevel"].Value)
225           Записывает в bIsRaceDetectorTrace значение sanitizerId == KnownLogEvents.Sanitizer_RaceDetector
228           Объявляет — Group summaryReason = match.Groups["SummaryReason"];
229           Если summaryReason.Success
232             Вызывает builder.Annotate(summaryReason, SanitizerIssueHandler.SummaryReason)
234           Вызывает builder.Annotate(match.Groups["SanitizerName"], SanitizerIssueHandler.SanitizerName)
237         Если builder.Current.TryMatch(SummaryPattern, out match)
240           Вызывает builder.Annotate(match.Groups["SummaryReason"], SanitizerIssueHandler.SummaryReason)
241           Вызывает builder.Annotate("SummarySourceFile", match.Groups["SourceFile"], SanitizerIssueHandler.SummarySourceFile)
244           Вызывает builder.AnnotateSourceFile(match.Groups["SourceFile"], "")
245           Вызывает builder.TryAnnotate(match.Groups["Line"], LogEventMarkup.LineNumber)
246           Вызывает builder.TryAnnotate(match.Groups["Column"], LogEventMarkup.ColumnNumber)
247           Вызывает builder.AnnotateSymbol(match.Groups["Symbol"])
249         Иначе
249           Если builder.Current.IsMatch(ReportEndPattern)
251             Возвращает builder.ToMatch(LogEventPriority.AboveNormal, reportLevel, sanitizerId)
254         Вызывает builder.MoveNext()
259 Возвращает null
```

<a id="sym-14977"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/ShaderEventMatcher.cs, строка 52 · method

```
Match(ILogCursor input)
```

AST · строки 52–90

```
54 Объявляет — Match? match;
55 Если input.TryMatch(s_pattern, out match)
57   Объявляет — LogLevel level = GetLogLevelFromSeverity(match);
59   Объявляет — LogEventBuilder builder = new(input);
60   Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
62   Объявляет — Match? fileMatch;
63   Если input.TryMatch(s_patternWithFile, out fileMatch)
65     Вызывает builder.AnnotateSourceFile(fileMatch.Groups["file"], "")
66     Вызывает builder.TryAnnotate(fileMatch.Groups["line"], LogEventMarkup.LineNumber)
67     Вызывает builder.TryAnnotate(fileMatch.Groups["column"], LogEventMarkup.ColumnNumber)
72   Объявляет — string? currentLine = input.CurrentLine;
73   Если currentLine != null
75     Объявляет — Match materialMatch = s_materialPattern.Match(currentLine);
76     Если materialMatch.Success
78       Вызывает builder.AddProperty("material", materialMatch.Groups["material"].Value)
82   Цикл с условием — while (builder.Next.IsMatch(s_content))
84     Вызывает builder.MoveNext()
87   Возвращает builder.ToMatch(LogEventPriority.AboveNormal, level, KnownLogEvents.Engine_ShaderCompiler)
89 Возвращает null
```

<a id="sym-14978"></a>

## GetLogLevelFromSeverity

Source/Programs/Shared/EpicGames.LogMatchers/ShaderEventMatcher.cs, строка 92 · method

```
GetLogLevelFromSeverity(Match match)
```

AST · строки 92–103

```
94 Объявляет — string severity = match.Groups["severity"].Value;
95 Если severity.Equals("Warning", StringComparison.Ordinal)
97   Возвращает LogLevel.Warning
100 Иначе
101   Возвращает LogLevel.Error
```

<a id="sym-14979"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/SourceFileLineEventMatcher.cs, строка 35 · method

```
Match(ILogCursor input)
```

AST · строки 35–61

```
37 Объявляет — Match? match;
38 Если input.TryMatch(s_pattern, out match)
40   Объявляет — LogLevel level = GetLogLevelFromSeverity(match);
42   Объявляет — LogEventBuilder builder = new(input);
44   Вызывает builder.AnnotateSourceFile(match.Groups["file"], "")
45   Вызывает builder.Annotate(match.Groups["severity"], LogEventMarkup.Severity)
46   Вызывает builder.TryAnnotate(match.Groups["line"], LogEventMarkup.LineNumber)
48   Объявляет — EventId eventId;
49   Если input.IsMatch(s_copyright)
51     Записывает в eventId значение KnownLogEvents.AutomationTool_MissingCopyright
54   Иначе
55     Записывает в eventId значение KnownLogEvents.AutomationTool_SourceFileLine
58   Возвращает builder.ToMatch(LogEventPriority.AboveNormal, level, eventId)
60 Возвращает null
```

<a id="sym-14980"></a>

## GetLogLevelFromSeverity

Source/Programs/Shared/EpicGames.LogMatchers/SourceFileLineEventMatcher.cs, строка 63 · method

```
GetLogLevelFromSeverity(Match match)
```

AST · строки 63–74

```
65 Объявляет — string severity = match.Groups["severity"].Value;
66 Если severity.Equals("WARNING", StringComparison.Ordinal)
68   Возвращает LogLevel.Warning
71 Иначе
72   Возвращает LogLevel.Error
```

<a id="sym-14981"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/SystemicEventMatcher.cs, строка 24 · method

```
Match(ILogCursor cursor)
```

AST · строки 24–117

```
26 Если cursor.IsMatch(s_ddc)
28   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.Systemic_SlowDDC)
30 Если cursor.IsMatch(s_pdbUtil)
32   Объявляет — LogEventBuilder builder = new(cursor);
33   Цикл с условием — while (builder.Next.IsMatch(s_pdbUtilSuffix))
35     Вызывает builder.MoveNext()
37   Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.Systemic_PdbUtil)
39 Если cursor.Contains("failed to submit")
41   Если cursor.CurrentLineNumber != cursor.MatchForwardsLimited(cursor.CurrentLineNumber, s_roboMerge, 5)
43     Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Low, LogLevel.Information, KnownLogEvents.Systemic_RoboMergeGateLocked)
46 Если cursor.IsMatch(s_hostDown)
48   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Low, LogLevel.Information, KnownLogEvents.Systemic_HostDownIOException)
50 Если cursor.Contains("LogXGEController: Warning: XGEControlWorker.exe does not exist")
52   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.Systemic_MissingXgeControlWorker)
55 Если cursor.IsMatch(s_missingFileList)
57   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Systemic_MissingFileList)
60 Если cursor.IsMatch(s_ubaCacheResponseTimeout)
62   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.High, LogLevel.Warning, KnownLogEvents.Systemic_UbaCacheResponseTimeout)
65 Если cursor.Contains("SignTool Error: The specified timestamp server either could not be reached or")
67   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Information, KnownLogEvents.Systemic_SignToolTimeStampServer)
69 Иначе
69   Если cursor.Contains("SignTool Error: An error occurred while attempting to sign")
71     Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Information, KnownLogEvents.Systemic_SignTool)
73 Если cursor.Contains("SignTool Error: SignedCode::Sign returned error: 0x80090027")
75   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
79 Если cursor.Contains("Error: SignerSign() failed")
81   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
83 Если cursor.Contains("SignTool Error: An unexpected internal error has occurred")
85   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
87 Если cursor.Contains("SignTool Error: No certificates were found that met all the given criteria.")
89   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
91 Если cursor.Contains("SignTool Error: An error occurred while attempting to load the signing")
93   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
95 Если cursor.Contains("Attempting to fix RTService...")
97   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
99 Если cursor.Contains("Attempted fix to signing service failed, retry attempt")
101   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
103 Если cursor.Contains("RTService service in an unhealthy state, attempting remediation.")
105   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
107 Если cursor.Contains("Unknown failure condition from signtool, assuming service is healthy.")
109   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
111 Если cursor.Contains("RTService Service is not running, starting...")
113   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Warning, KnownLogEvents.Systemic_SignTool)
116 Возвращает null
```

<a id="sym-14982"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/UnsecureHttpMatcher.cs, строка 10 · method

```
Match(ILogCursor cursor)
```

AST · строки 10–18

```
12 Если cursor.Contains("WARNING: Insecure HTTP request")
14   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Information, KnownLogEvents.Systemic_SignToolTimeStampServer)
17 Возвращает null
```

<a id="sym-14983"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/WorldLeakEventMatcher.cs, строка 54 · method

```
Match(ILogCursor cursor)
```

AST · строки 54–124

```
56 Объявляет — Match? match;
57 Объявляет — bool bFoundLingeringReference = false;
58 Объявляет — bool bFoundFirstObject = false;
59 Если cursor.TryMatch(ReportStartPattern, out _)
61   Объявляет — EventId eventId = KnownLogEvents.WorldLeak;
62   Объявляет — LogLevel reportLevel = LogLevel.Error;
64   Объявляет — LogEventBuilder builder = new(cursor);
66   Вызывает builder.MoveNext()
68   Цикл с условием — while (builder.Current.CurrentLine != null)
70     Если builder.Current.TryMatch(ReportCallstackPattern, out match)
72       Тело цикла — do
74         Вызывает builder.AnnotateSymbol(match!.Groups["Symbol"])
75         Вызывает builder.AnnotateSourceFile(match.Groups["SourceFile"], "")
76         Вызывает builder.TryAnnotate(match.Groups["Line"], LogEventMarkup.LineNumber)
78         Вызывает builder.MoveNext()
72       Условие продолжения — builder.Current.TryMatch(ReportCallstackPattern, out match)
82       Если builder.Current.CurrentLine == null
84         Возвращает null
90     Если !bFoundLingeringReference && builder.Next != null && builder.Next.TryMatch(ReportLingeringReferenceUnderlinePattern, out _)
93       Если builder.Current.TryMatch(ReportLingeringReference, out match)
95         Если match.Groups.TryGetValue("ObjectText", out Group? group) && !String.IsNullOrEmpty(group.Value)
97           Вызывает builder.Annotate(group, WorldLeakIssueHandler.LingeringReference)
98           Записывает в bFoundLingeringReference значение true
102     Иначе
102       Если builder.Current.IsMatch(ReportEndPattern)
104         Возвращает builder.ToMatch(LogEventPriority.High, reportLevel, eventId)
106       Иначе
106         Если !bFoundFirstObject && builder.Current.TryMatch(ReportBodyPattern, out match)
109           Если match.Groups.TryGetValue("ObjectFlags", out Group? objectFlagGroup) && !String.IsNullOrEmpty(objectFlagGroup.Value)
111             Вызывает builder.TryAnnotate(objectFlagGroup, WorldLeakIssueHandler.ObjectFlags)
113           Если match.Groups.TryGetValue("ObjectText", out Group? objectTextGroup) && !String.IsNullOrEmpty(objectTextGroup.Value)
115             Вызывает builder.TryAnnotate(objectTextGroup, WorldLeakIssueHandler.ObjectText)
116             Записывает в bFoundFirstObject значение true
119     Вызывает builder.MoveNext()
123 Возвращает null
```

<a id="sym-14984"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/WriteDummyPipeMatcher.cs, строка 10 · method

```
Match(ILogCursor cursor)
```

AST · строки 10–20

```
14 Если cursor.Contains("Cannot write to dummy pipe")
16   Возвращает new LogEventBuilder(cursor).ToMatch(LogEventPriority.Normal, LogLevel.Information, KnownLogEvents.Systemic_SignToolTimeStampServer)
19 Возвращает null
```

<a id="sym-14985"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/XoreaxEventMatcher.cs, строка 33 · method

```
Match(ILogCursor cursor)
```

AST · строки 33–121

```
35 Если cursor.IsMatch(s_cacheWarning) || cursor.IsMatch(s_cacheWarning2) || cursor.IsMatch(s_cacheWarning3)
37   Объявляет — LogEventBuilder builder = new(cursor);
38   Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.Systemic_Xge_CacheLimit)
41 Если cursor.IsMatch(s_buildService)
43   Объявляет — LogEventBuilder builder = new(cursor);
44   Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.Systemic_Xge_ServiceNotRunning)
47 Если cursor.IsMatch(s_xgConsole)
49   Объявляет — LogEventBuilder builder = new(cursor);
50   Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Systemic_Xge_BuildFailed)
53 Если cursor.IsMatch(s_buildSystemError)
55   Объявляет — LogEventBuilder builder = new(cursor);
56   Вызывает builder.MoveNext()
58   Цикл — for (int idx = 0; idx < 100; idx++)
60     Если builder.Current.IsMatch(idx, s_buildSystemErrorEnd)
62       Вызывает builder.MoveNext(idx)
63       Выходит из ближайшего цикла или switch — break;
67   Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Error, KnownLogEvents.Systemic_Xge)
70 Если cursor.IsMatch(s_buildSystemWarning)
72   Объявляет — LogEventBuilder builder = new(cursor);
73   Если builder.Next.TryMatch(s_buildSystemWarningNext, out Match? prefix)
75     Вызывает builder.MoveNext()
77     Объявляет — string message = prefix.Groups[2].Value;
79     Объявляет — EventId eventId = KnownLogEvents.Systemic_Xge;
80     Если Regex.IsMatch(message, "Failed to connect to Coordinator") || Regex.IsMatch(message, "Failed to connect to Primary Coordinator")
82       Записывает в eventId значение KnownLogEvents.Systemic_Xge_Standalone
85     Объявляет — Regex prefixPattern = new($"^{Regex.Escape(prefix.Groups[1].Value)}\\s");
86     Цикл с условием — while (builder.Next.IsMatch(prefixPattern))
88       Вызывает builder.MoveNext()
91     Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Information, eventId)
95 Если cursor.IsMatch(s_buildSystemWarningSummary)
97   Объявляет — LogEventBuilder builder = new(cursor);
98   Если builder.Next.TryMatch(s_buildSystemWarningSummaryNext, out Match? prefix)
100     Вызывает builder.MoveNext()
102     Объявляет — string message = prefix.Groups[2].Value;
104     Объявляет — EventId eventId = KnownLogEvents.Systemic_Xge;
105     Если Regex.IsMatch(message, "Failed to connect to Primary Coordinator")
107       Записывает в eventId значение KnownLogEvents.Systemic_Xge_Standalone
110     Объявляет — Regex prefixPattern = new($"^{Regex.Escape(prefix.Groups[1].Value)}\\s");
111     Цикл с условием — while (builder.Next.IsMatch(prefixPattern))
113       Вызывает builder.MoveNext()
116     Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Information, eventId)
120 Возвращает null
```

<a id="sym-14986"></a>

## Match

Source/Programs/Shared/EpicGames.LogMatchers/ZenCliEventMatcher.cs, строка 23 · method

```
Match(ILogCursor input)
```

AST · строки 23–41

```
27 Объявляет — Match? httpMatch;
28 Если input.TryMatch(s_httpOperationErrorPattern, out httpMatch) || input.TryMatch(s_httpRequestErrorPattern, out httpMatch) || input.TryMatch(s_httpRequestJsonErrorPattern, out httpMatch)
30   Объявляет — LogEventBuilder builder = new(input);
31   Объявляет — string httpError = httpMatch.Groups["http_error"].Value;
34   Если httpError is "502" or "504"
36     Возвращает builder.ToMatch(LogEventPriority.High, LogLevel.Information, KnownLogEvents.ZenCli_Event)
40 Возвращает null
```

<a id="sym-14987"></a>

## Range

Source/Programs/Shared/EpicGames.MongoDB/MongoExtensions.cs, строка 23 · method

```
Range(this IFindFluent<TDocument, TProjection> query, int? index, int? count)
```

AST · строки 23–34

```
25 Если index != null
27   Записывает в query значение query.Skip(index.Value)
29 Если count != null
31   Записывает в query значение query.Limit(count.Value)
33 Возвращает query
```

<a id="sym-14988"></a>

## InsertOneIgnoreDuplicatesAsync

Source/Programs/Shared/EpicGames.MongoDB/MongoExtensions.cs, строка 64 · method

```
InsertOneIgnoreDuplicatesAsync(this IMongoCollection<TDocument> collection, TDocument newDocument)
```

AST · строки 64–82

```
66 Защищённый блок — try
68   Операция — await collection.InsertOneAsync(newDocument)
69   Возвращает true
71   Обработчик исключения — catch (MongoWriteException ex)
73     Если ex.WriteError.Category == ServerErrorCategory.DuplicateKey
75       Возвращает false
78     Иначе
79       Выбрасывает исключение — throw;
```

<a id="sym-14989"></a>

## Expr

Source/Programs/Shared/EpicGames.MongoDB/MongoExtensions.cs, строка 134 · method

```
Expr(this FilterDefinitionBuilder<TDocument> filter, Expression<Func<TDocument, bool>> expression)
```

AST · строки 134–137

```
136 Возвращает expression
```

<a id="sym-14990"></a>

## ToObjectId

Source/Programs/Shared/EpicGames.MongoDB/ObjectIdHelpers.cs, строка 9 · method

```
ToObjectId(this string text)
```

AST · строки 9–19

```
11 Если text.Length == 0
13   Возвращает ObjectId.Empty
16 Иначе
17   Возвращает ObjectId.Parse(text)
```

<a id="sym-14991"></a>

## SingletonDocumentAttribute

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 28 · method

```
SingletonDocumentAttribute(string id)
```

Границы Ctags · строки 28–31

```
30 Записывает в Id значение id
```

<a id="sym-14992"></a>

## SingletonBase

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 53 · method

```
SingletonBase()
```

Границы Ctags · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-14993"></a>

## SingletonBase

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 61 · method

```
SingletonBase(ObjectId id)
```

Границы Ctags · строки 61–64

```
63 Записывает в Id значение id
```

<a id="sym-14994"></a>

## GetSingletonId

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 73 · method

```
GetSingletonId()
```

AST · строки 73–77

```
75 Объявляет — SingletonDocumentAttribute? attribute = typeof(T).GetCustomAttribute<SingletonDocumentAttribute>() ?? throw new Exception($"Type {typeof(T).Name} is missing a {nameof(SingletonDocumentAttribute)} annotation");
76 Возвращает ObjectId.Parse(attribute.Id)
```

<a id="sym-14995"></a>

## GetAsync

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 101 · method

```
GetAsync()
```

Комментарий исходника

```
<summary>
Gets the current document
</summary>
<returns>The current document</returns>
```

<a id="sym-14996"></a>

## TryUpdateAsync

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 108 · method

```
TryUpdateAsync(T value)
```

Комментарий исходника

```
<summary>
Attempts to update the document
</summary>
<param name="value">New state of the document</param>
<returns>True if the document was updated, false otherwise</returns>
```

<a id="sym-14997"></a>

## SingletonDocument

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 130 · method

```
SingletonDocument()
```

Границы Ctags · строки 130–133

```
132 Вызывает BsonClassMap.RegisterClassMap<T>()
```

<a id="sym-14998"></a>

## SingletonDocument

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 139 · method

```
SingletonDocument(IMongoCollection<SingletonBase> collection)
```

Границы Ctags · строки 139–145

```
141 Записывает в _collection значение collection.OfType<T>()
143 Объявляет — SingletonDocumentAttribute? attribute = typeof(T).GetCustomAttribute<SingletonDocumentAttribute>() ?? throw new Exception($"Type {typeof(T).Name} is missing a {nameof(SingletonDocumentAttribute)} annotation");
144 Записывает в _objectId значение new ObjectId(attribute.Id)
```

<a id="sym-14999"></a>

## GetAsync

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 148 · method

```
GetAsync()
```

AST · строки 148–162

```
150 Цикл — for (; ; )
152   Объявляет — T? @object = await _collection.Find<T>(x => x.Id == _objectId).FirstOrDefaultAsync();
153   Если @object != null
155     Возвращает @object
158   Объявляет — T newItem = new();
159   Записывает в newItem.Id значение _objectId
160   Операция — await _collection.InsertOneAsync(newItem)
```

<a id="sym-15000"></a>

## TryUpdateAsync

Source/Programs/Shared/EpicGames.MongoDB/SingletonDocument.cs, строка 165 · method

```
TryUpdateAsync(T value)
```

AST · строки 165–185

```
167 Объявляет — int prevRevision = value.Revision++;
168 Защищённый блок — try
170   Объявляет — ReplaceOneResult result = await _collection.ReplaceOneAsync(x => x.Id == _objectId && x.Revision == prevRevision, value, new ReplaceOptions { IsUpsert = true });
171   Возвращает result.MatchedCount > 0
173   Обработчик исключения — catch (MongoWriteException ex)
176     Если ex.WriteError != null && ex.WriteError.Category == ServerErrorCategory.DuplicateKey
178       Возвращает false
181     Иначе
182       Выбрасывает исключение — throw;
```

