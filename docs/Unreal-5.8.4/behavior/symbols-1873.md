# Записи 1872001–1873000

[По модулям](README.md) · [Предыдущий том](symbols-1872.md) · [Следующий том](symbols-1874.md)

<a id="sym-1872001"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::update

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 238 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::update(const TreeT & tree)
```

AST · строки 238–243

```
240 Вызывает this->clear()
241 Записывает в mAcc значение AccT(tree)
242 Вызывает this->init(tree)
```

<a id="sym-1872002"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::clear()
```

AST · строки 246–250

```
248 Вызывает mRootNodes.clear()
249 Вызывает mRootTiles.clear()
```

<a id="sym-1872003"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 253 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::init(const TreeT & tree)
```

AST · строки 253–262

```
255 Объявляет — const auto &root = tree.root();
256 Цикл — for (auto i = root.cbeginChildOn(); i; ++i)
257   Вызывает mRootNodes.emplace_back(i.getCoord(), &*i)
259 Цикл — for (auto i = root.cbeginValueOn(); i; ++i)
260   Вызывает mRootTiles.emplace_back(root, i.getCoord(), *i)
```

<a id="sym-1872004"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 265 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues(const CoordBBox & bbox,bool useAccessor) const
```

AST · строки 265–287

```
268 Если (useAccessor)
269   Если (mAcc.isValueOn( (bbox.min() + bbox.max())>>1 ))
269     Возвращает true
270 Иначе
271   Если (mAcc.tree().isValueOn( (bbox.min() + bbox.max())>>1 ))
271     Возвращает true
274 Перебор — for (auto& tile : mRootTiles)
275   Если (tile.bbox.hasOverlap(bbox))
275     Возвращает true
277 Перебор — for (auto& node : mRootNodes)
278   Если (!node.bbox.hasOverlap(bbox))
279     Переходит к следующей итерации — continue;
280   Иначе
280     Если (node.bbox.isInside(bbox))
281       Возвращает this->anyActiveValues(node.child, bbox)
282     Иначе
282       Если (this->anyActiveValues(node.child, bbox))
283         Возвращает true
286 Возвращает false
```

<a id="sym-1872005"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 290 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels(const CoordBBox & bbox) const
```

AST · строки 290–302

```
292 Перебор — for (auto& node : mRootNodes)
293   Если (!node.bbox.hasOverlap(bbox))
294     Переходит к следующей итерации — continue;
295   Иначе
295     Если (node.bbox.isInside(bbox))
296       Возвращает this->anyActiveVoxels(node.child, bbox)
297     Иначе
297       Если (this->anyActiveVoxels(node.child, bbox))
298         Возвращает true
301 Возвращает false
```

<a id="sym-1872006"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 305 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles(const CoordBBox & bbox) const
```

AST · строки 305–320

```
307 Перебор — for (auto& tile : mRootTiles)
308   Если (tile.bbox.hasOverlap(bbox))
308     Возвращает true
310 Перебор — for (auto& node : mRootNodes)
311   Если (!node.bbox.hasOverlap(bbox))
312     Переходит к следующей итерации — continue;
313   Иначе
313     Если (node.bbox.isInside(bbox))
314       Возвращает this->anyActiveTiles(node.child, bbox)
315     Иначе
315       Если (this->anyActiveTiles(node.child, bbox))
316         Возвращает true
319 Возвращает false
```

<a id="sym-1872007"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 323 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count(const CoordBBox & bbox) const
```

AST · строки 323–349

```
325 Объявляет — Index64 count = 0;
326 Перебор — for (auto& tile : mRootTiles)
327   Если (!tile.bbox.hasOverlap(bbox))
328     Переходит к следующей итерации — continue;
329   Иначе
329     Если (tile.bbox.isInside(bbox))
330       Возвращает bbox.volume()
331     Иначе
331       Если (bbox.isInside(tile.bbox))
332         Обновляет count операцией += с RootChildType::NUM_VOXELS
333       Иначе
334         Объявляет — auto tmp = tile.bbox;
335         Вызывает tmp.intersect(bbox)
336         Обновляет count операцией += с tmp.volume()
339 Перебор — for (auto &node : mRootNodes)
340   Если ( !node.bbox.hasOverlap(bbox) )
341     Переходит к следующей итерации — continue;
342   Иначе
342     Если ( node.bbox.isInside(bbox) )
343       Возвращает this->count(node.child, bbox)
344     Иначе
345       Обновляет count операцией += с this->count(node.child, bbox)
348 Возвращает count
```

<a id="sym-1872008"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 353 · function

```
std::vector<TileData<typename TreeT::ValueType>> openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles(const CoordBBox & bbox) const
```

AST · строки 353–381

```
355 Объявляет — std::vector<TileDataT> tiles;
356 Перебор — for (auto& tile : mRootTiles)
357   Если (!tile.bbox.hasOverlap(bbox))
358     Переходит к следующей итерации — continue;
359   Иначе
359     Если (tile.bbox.isInside(bbox))
360       Вызывает tiles.emplace_back(bbox, tile.value, tile.level)
361       Возвращает tiles
362     Иначе
362       Если (bbox.isInside(tile.bbox))
363         Вызывает tiles.push_back(tile)
364       Иначе
365         Объявляет — auto tmp = tile.bbox;
366         Вызывает tmp.intersect(bbox)
367         Вызывает tiles.emplace_back(tmp, tile.value, tile.level)
370 Перебор — for (auto &node : mRootNodes)
371   Если ( !node.bbox.hasOverlap(bbox) )
372     Переходит к следующей итерации — continue;
373   Иначе
373     Если ( node.bbox.isInside(bbox) )
374       Вызывает this->activeTiles(node.child, bbox, tiles)
375       Возвращает tiles
376     Иначе
377       Вызывает this->activeTiles(node.child, bbox, tiles)
380 Возвращает tiles
```

<a id="sym-1872009"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::getBBoxMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 385 · function

```
NodeT::NodeMaskType openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::getBBoxMask(const CoordBBox & bbox,const NodeT * node) const
```

AST · строки 385–406

```
387 Объявляет — typename NodeT::NodeMaskType mask;
388 Объявляет — auto b = node->getNodeBoundingBox();
389 Вызывает OPENVDB_ASSERT( bbox.hasOverlap(b) )
390 Если ( bbox.isInside(b) )
391   Вызывает mask.setOn()
392 Иначе
393   Вызывает b.intersect(bbox)
395   Обновляет b.min() операцией &= с NodeT::DIM-1u
396   Обновляет b.min() операцией >>= с NodeT::ChildNodeType::TOTAL
397   Обновляет b.max() операцией &= с NodeT::DIM-1u
398   Обновляет b.max() операцией >>= с NodeT::ChildNodeType::TOTAL
399   Вызывает OPENVDB_ASSERT( b.hasVolume() )
400   Объявляет — auto it = b.begin();
401   Цикл — for (const Coord& ijk = *it; it; ++it)
402     Вызывает mask.setOn(ijk[2] + (ijk[1] << NodeT::LOG2DIM) + (ijk[0] << 2*NodeT::LOG2DIM))
405 Возвращает mask
```

<a id="sym-1872010"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 410 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues(const NodeT * node,const CoordBBox & bbox) const
```

AST · строки 410–427

```
413 Объявляет — auto mask = this->getBBoxMask(bbox, node);
416 Объявляет — const auto tmp = mask & node->getValueMask();
417 Если (!tmp.isOff())
417   Возвращает true
420 Обновляет mask операцией &= с node->getChildMask()
421 Объявляет — const auto* table = node->getTable();
422 Объявляет — bool active = false;
423 Цикл — for (auto i = mask.beginOn(); !active && i; ++i)
424   Записывает в active значение this->anyActiveValues(table[i.pos()].getChild(), bbox)
426 Возвращает active
```

<a id="sym-1872011"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 431 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels(const NodeT * node,const CoordBBox & bbox) const
```

AST · строки 431–444

```
434 Объявляет — auto mask = this->getBBoxMask(bbox, node);
437 Обновляет mask операцией &= с node->getChildMask()
438 Объявляет — const auto* table = node->getTable();
439 Объявляет — bool active = false;
440 Цикл — for (auto i = mask.beginOn(); !active && i; ++i)
441   Записывает в active значение this->anyActiveVoxels(table[i.pos()].getChild(), bbox)
443 Возвращает active
```

<a id="sym-1872012"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 447 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels(const typename TreeT::LeafNodeType * leaf,const CoordBBox & bbox) const
```

AST · строки 447–460

```
449 Объявляет — const auto &mask = leaf->getValueMask();
452 Если (bbox.isInside(leaf->getNodeBoundingBox()))
452   Возвращает !mask.isOff()
453 Если (mask.isOn())
453   Возвращает true
455 Объявляет — bool active = false;
456 Цикл — for (auto i = leaf->cbeginValueOn(); !active && i; ++i)
457   Записывает в active значение bbox.isInside(i.getCoord())
459 Возвращает active
```

<a id="sym-1872013"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 464 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles(const NodeT * node,const CoordBBox & bbox) const
```

AST · строки 464–482

```
467 Объявляет — auto mask = this->getBBoxMask(bbox, node);
470 Объявляет — const auto tmp = mask & node->getValueMask();
471 Если (!tmp.isOff())
471   Возвращает true
473 Объявляет — bool active = false;
474 Если (NodeT::LEVEL>1)
475   Обновляет mask операцией &= с node->getChildMask()
476   Объявляет — const auto* table = node->getTable();
477   Цикл — for (auto i = mask.beginOn(); !active && i; ++i)
478     Записывает в active значение this->anyActiveTiles(table[i.pos()].getChild(), bbox)
481 Возвращает active
```

<a id="sym-1872014"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 485 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count(const typename TreeT::LeafNodeType * leaf,const CoordBBox & bbox) const
```

AST · строки 485–500

```
487 Объявляет — Index64 count = 0;
488 Объявляет — auto b = leaf->getNodeBoundingBox();
489 Если (b.isInside(bbox))
490   Записывает в count значение leaf->onVoxelCount()
491 Иначе
491   Если (leaf->isDense())
492     Вызывает b.intersect(bbox)
493     Записывает в count значение b.volume()
494   Иначе
494     Если (b.hasOverlap(bbox))
495       Цикл — for (auto i = leaf->cbeginValueOn(); i; ++i)
496         Если (bbox.isInside(i.getCoord()))
496           Операция — ++count
499 Возвращает count
```

<a id="sym-1872015"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 504 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count(const NodeT * node,const CoordBBox & bbox) const
```

AST · строки 504–546

```
506 Объявляет — Index64 count = 0;
509 Объявляет — auto mask = this->getBBoxMask(bbox, node);
510 Объявляет — const auto childMask = mask & node->getChildMask();
511 Обновляет mask операцией &= с node->getValueMask()
512 Объявляет — const auto* table = node->getTable();
515 Операция — using ChildT = typename NodeT::ChildNodeType;
516 Операция — using RangeT = tbb::blocked_range<typename std::vector<const ChildT*>::iterator>;
517 Объявляет — std::vector<const ChildT*> childNodes(childMask.countOn());
518 Объявляет — int j=0;
519 Цикл — for (auto i = childMask.beginOn(); i; ++i, ++j)
519   Записывает в childNodes[j] значение table[i.pos()].getChild()
520 Обновляет count операцией += с tbb::parallel_reduce( RangeT(childNodes.begin(), childNodes.end()), 0, [&](const RangeT& r, Index64 sum)->Index64 { for ( auto i = r.begin(); i != r.end(); ++i ) sum += this->count(*i, bbox); return sum; }, []( Index64 a, Index64 b )->Index64 { return a+b; } )
529 Объявляет — std::vector<Coord> coords(mask.countOn());
530 Операция — using RangeT = tbb::blocked_range<typename std::vector<Coord>::iterator>;
531 Объявляет — int j=0;
532 Цикл — for (auto i = mask.beginOn(); i; ++i, ++j)
532   Записывает в coords[j] значение node->offsetToGlobalCoord(i.pos())
533 Обновляет count операцией += с tbb::parallel_reduce( RangeT(coords.begin(), coords.end()), 0, [&bbox](const RangeT& r, Index64 sum)->Index64 { for ( auto i = r.begin(); i != r.end(); ++i ) { auto b = CoordBBox::createCube(*i, NodeT::ChildNodeType::DIM); b.intersect(bbox); sum += b.volume(); } return sum; }, []( Index64 a, Index64 b )->Index64 { return a+b; } )
545 Возвращает count
```

<a id="sym-1872016"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 521 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550102(const RangeT& r, Index64 sum)
```

Лямбда AST · строки 521–524

```
521 Захват лямбды — [&]
522 Цикл — for ( auto i = r.begin(); i != r.end(); ++i )
522   Обновляет sum операцией += с this->count(*i, bbox)
523 Возвращает sum
```

<a id="sym-1872017"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 524 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550202( Index64 a, Index64 b )
```

Лямбда AST · строки 524–524

```
524 Захват лямбды — []
524 Возвращает a+b
```

<a id="sym-1872018"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 534 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550302(const RangeT& r, Index64 sum)
```

Лямбда AST · строки 534–541

```
534 Захват лямбды — [&bbox]
535 Цикл — for ( auto i = r.begin(); i != r.end(); ++i )
536   Объявляет — auto b = CoordBBox::createCube(*i, NodeT::ChildNodeType::DIM);
537   Вызывает b.intersect(bbox)
538   Обновляет sum операцией += с b.volume()
540 Возвращает sum
```

<a id="sym-1872019"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 541 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count::__anone5d705550402( Index64 a, Index64 b )
```

Лямбда AST · строки 541–541

```
541 Захват лямбды — []
541 Возвращает a+b
```

<a id="sym-1872020"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 551 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles(const NodeT * node,const CoordBBox & bbox,std::vector<TileDataT> & tiles) const
```

AST · строки 551–581

```
554 Объявляет — auto mask = this->getBBoxMask(bbox, node);
555 Объявляет — const auto childMask = mask & node->getChildMask();
556 Обновляет mask операцией &= с node->getValueMask()
558 Если (NodeT::LEVEL > 1)
559   Объявляет — const auto* table = node->getTable();
560   Цикл — for (auto i = childMask.beginOn(); i; ++i)
560     Вызывает this->activeTiles(table[i.pos()].getChild(), bbox, tiles)
563 Объявляет — const size_t tileCount = mask.countOn();
564 Если (tileCount < 8)
565   Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
566     Вызывает tiles.emplace_back(*node, iter.pos())
567     Вызывает tiles.back().bbox.intersect(bbox)
569 Иначе
570   Объявляет — std::vector<TileDataT> tmp( tileCount );
571   Объявляет — int n = 0;
572   Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
572     Записывает в tmp[n++].level значение iter.pos()
573   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, tileCount, 8), [&](const tbb::blocked_range<size_t>& r) { for ( size_t i = r.begin(); i != r.end(); ++i ) { tmp[i] = TileDataT(*node, tmp[i].level); tmp[i].bbox.intersect(bbox); } })
579   Вызывает tiles.insert(tiles.end(), tmp.begin(), tmp.end())
```

<a id="sym-1872021"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles::__anone5d705550502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 573 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles::__anone5d705550502(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 573–578

```
573 Захват лямбды — [&]
574 Цикл — for ( size_t i = r.begin(); i != r.end(); ++i )
575   Записывает в tmp[i] значение TileDataT(*node, tmp[i].level)
576   Вызывает tmp[i].bbox.intersect(bbox)
```

<a id="sym-1872022"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::RootChild::RootChild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 588 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::RootChild::RootChild(const Coord & ijk=Coord (),const RootChildType * ptr=nullptr)
```

AST · строки 588–591

```
589 Инициализирует — : bbox(CoordBBox::createCube(ijk, RootChildType::DIM)), child(ptr)
590 Пустое тело функции.
```

<a id="sym-1872023"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 605 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData()
```

Явное объявление · строки 605–605

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872024"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 608 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData(const CoordBBox & b,const ValueType & v,Index l,bool active=true)
```

AST · строки 608–609

```
609 Инициализирует — : bbox(b), value(v), level(l), state(active)
609 Пустое тело функции.
```

<a id="sym-1872025"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 617 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData(const ParentNodeT & parent,Index childIdx)
```

AST · строки 617–626

```
618 Инициализирует — : bbox(CoordBBox::createCube(parent.offsetToGlobalCoord(childIdx), parent.getChildDim())) , level(parent.getLevel()) , state(true)
622 Вызывает OPENVDB_ASSERT(childIdx < ParentNodeT::NUM_VALUES)
623 Вызывает OPENVDB_ASSERT(parent.isChildMaskOff(childIdx))
624 Вызывает OPENVDB_ASSERT(parent.isValueMaskOn(childIdx))
625 Записывает в value значение parent.getTable()[childIdx].getValue()
```

<a id="sym-1872026"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 631 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TileData::TileData(const ParentNodeT & parent,const Coord & ijk,const ValueType & v)
```

AST · строки 631–637

```
632 Инициализирует — : bbox(CoordBBox::createCube(ijk, parent.getChildDim())) , value(v) , level(parent.getLevel()) , state(true)
636 Пустое тело функции.
```

<a id="sym-1872027"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::anyActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 645 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::anyActiveValues(const TreeT & tree,const CoordBBox & bbox)
```

AST · строки 645–649

```
647 Объявляет — FindActiveValues<TreeT> op(tree);
648 Возвращает op.anyActiveValues(bbox)
```

<a id="sym-1872028"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 654 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::anyActiveVoxels(const TreeT & tree,const CoordBBox & bbox)
```

AST · строки 654–658

```
656 Объявляет — FindActiveValues<TreeT> op(tree);
657 Возвращает op.anyActiveVoxels(bbox)
```

<a id="sym-1872029"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::anyActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 663 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::anyActiveTiles(const TreeT & tree,const CoordBBox & bbox)
```

AST · строки 663–667

```
665 Объявляет — FindActiveValues<TreeT> op(tree);
666 Возвращает op.anyActiveTiles(bbox)
```

<a id="sym-1872030"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::noActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 672 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::noActiveValues(const TreeT & tree,const CoordBBox & bbox)
```

AST · строки 672–676

```
674 Объявляет — FindActiveValues<TreeT> op(tree);
675 Возвращает op.noActiveValues(bbox)
```

<a id="sym-1872031"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 681 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveValues(const TreeT & tree,const CoordBBox & bbox)
```

Возвращает результат tools::countActiveVoxels с аргументами tree, bbox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает tools::countActiveVoxels(tree, bbox)
```

<a id="sym-1872032"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activeTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 689 · function

```
std::vector<TileData<typename TreeT::ValueType>> openvdb::OPENVDB_VERSION_NAME::tools::activeTiles(const TreeT & tree,const CoordBBox & bbox)
```

AST · строки 689–693

```
691 Объявляет — FindActiveValues<TreeT> op(tree);
692 Возвращает op.activeTiles(bbox)
```

<a id="sym-1872033"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 56 · prototype

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::cpt(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872116)

<a id="sym-1872034"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 60 · prototype

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::cpt(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872117)

<a id="sym-1872035"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 64 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::cpt(const GridType & grid,bool threaded=true)
```

AST · строки 64–67

```
66 Возвращает cpt<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872036"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 71 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::cpt(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 71–74

```
73 Возвращает cpt<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872037"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 84 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::curl(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872118)

<a id="sym-1872038"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 88 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::curl(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872119)

<a id="sym-1872039"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 92 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::curl(const GridType & grid,bool threaded=true)
```

AST · строки 92–95

```
94 Возвращает curl<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872040"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 99 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::curl(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 99–102

```
101 Возвращает curl<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872041"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 113 · prototype

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::divergence(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872120)

<a id="sym-1872042"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 117 · prototype

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::divergence(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872121)

<a id="sym-1872043"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 121 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::divergence(const GridType & grid,bool threaded=true)
```

AST · строки 121–124

```
123 Возвращает divergence<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872044"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 128 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::divergence(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 128–131

```
130 Возвращает divergence<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872045"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 142 · prototype

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::gradient(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872122)

<a id="sym-1872046"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 146 · prototype

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::gradient(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872123)

<a id="sym-1872047"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 150 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::gradient(const GridType & grid,bool threaded=true)
```

AST · строки 150–153

```
152 Возвращает gradient<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872048"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 157 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::gradient(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 157–160

```
159 Возвращает gradient<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872049"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 170 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::laplacian(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872124)

<a id="sym-1872050"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 174 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::laplacian(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872125)

<a id="sym-1872051"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 178 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::laplacian(const GridType & grid,bool threaded=true)
```

AST · строки 178–181

```
180 Возвращает laplacian<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872052"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 185 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::laplacian(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 185–188

```
187 Возвращает laplacian<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872053"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 198 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872126)

<a id="sym-1872054"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 202 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872127)

<a id="sym-1872055"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 206 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature(const GridType & grid,bool threaded=true)
```

AST · строки 206–209

```
208 Возвращает meanCurvature<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872056"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 213 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 213–216

```
215 Возвращает meanCurvature<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872057"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 227 · prototype

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::magnitude(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872128)

<a id="sym-1872058"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 231 · prototype

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::magnitude(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872129)

<a id="sym-1872059"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 235 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::magnitude(const GridType & grid,bool threaded=true)
```

AST · строки 235–238

```
237 Возвращает magnitude<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872060"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 242 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::magnitude(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 242–245

```
244 Возвращает magnitude<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872061"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 255 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::normalize(const GridType & grid,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872130)

<a id="sym-1872062"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 259 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::normalize(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872131)

<a id="sym-1872063"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 263 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::normalize(const GridType & grid,bool threaded=true)
```

AST · строки 263–266

```
265 Возвращает normalize<GridType, util::NullInterrupter>(grid, threaded, nullptr)
```

<a id="sym-1872064"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 270 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::normalize(const GridType & grid,const MaskT & mask,bool threaded=true)
```

AST · строки 270–273

```
272 Возвращает normalize<GridType, MaskT, util::NullInterrupter>(grid, mask, threaded, nullptr)
```

<a id="sym-1872065"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::GridOperator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 309 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::GridOperator(const InGridT & grid,const MaskGridType * mask,const MapT & map,InterruptT * interrupt=nullptr,bool densify=true)
```

AST · строки 309–317

```
311 Инициализирует — : mAcc(grid.getConstAccessor()) , mMap(map) , mInterrupt(interrupt) , mMask(mask) , mDensify(densify)
316 Пустое тело функции.
```

<a id="sym-1872066"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::GridOperator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 318 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::GridOperator(const GridOperator &)
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872067"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 319 · prototype

```
GridOperator & openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::operator =(const GridOperator &)
```

Явное объявление · строки 319–319

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1872068"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::~GridOperator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 320 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::~GridOperator()
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872069"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 322 · function

```
OutGridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::process(bool threaded=true)
```

AST · строки 322–380

```
324 Если (mInterrupt)
324   Вызывает mInterrupt->start("Processing grid")
327 Объявляет — typename InGridT::TreeType tmp(mAcc.tree().background());
328 Объявляет — typename OutGridT::ValueType backg = OperatorT::result(mMap, tmp, math::Coord(0));
335 Объявляет — typename OutTreeT::Ptr tree(new OutTreeT(mAcc.tree(), backg, TopologyCopy()));
336 Если (mDensify)
336   Вызывает tree->voxelizeActiveTiles()
339 Объявляет — typename OutGridT::Ptr result(new OutGridT(tree));
342 Если (mMask)
343   Вызывает result->topologyIntersection(*mMask)
347 Вызывает result->setTransform(math::Transform::Ptr(new math::Transform( mMap.copy() )))
349 Объявляет — LeafManagerT leafManager(*tree);
351 Если (threaded)
352   Вызывает tbb::parallel_for(leafManager.leafRange(), *this)
353 Иначе
354   Вызывает (*this)(leafManager.leafRange())
358 Если (!mDensify)
359   Операция — using TileIter = typename OutTreeT::ValueOnIter;
361   Объявляет — TileIter tileIter = tree->beginValueOn();
362   Вызывает tileIter.setMaxDepth(tileIter.getLeafDepth() - 1)
364   Объявляет — AccessorT inAcc = mAcc;
365   Объявляет — auto tileOp = [this, inAcc](const TileIter& it) { // Apply the operator to the input grid's tile value at the iterator's // current coordinates, and set the output tile's value to the result. it.setValue(OperatorT::result(this->mMap, inAcc, it.getCoord())); };
373   Вызывает tools::foreach(tileIter, tileOp, threaded, /*shareFunctor=*/false)
376 Если (mDensify)
376   Вызывает tree->prune()
378 Если (mInterrupt)
378   Вызывает mInterrupt->end()
379 Возвращает result
```

<a id="sym-1872070"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::process::__anon34cfa48d0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 365 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::process::__anon34cfa48d0102(const TileIter& it)
```

Лямбда AST · строки 365–369

```
365 Захват лямбды — [this, inAcc]
368 Вызывает it.setValue(OperatorT::result(this->mMap, inAcc, it.getCoord()))
```

<a id="sym-1872071"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 387 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::gridop::GridOperator::operator ()(const typename LeafManagerT::LeafRange & range) const
```

AST · строки 387–398

```
389 Если (util::wasInterrupted(mInterrupt))
390   Вызывает thread::cancelGroupExecution()
393 Цикл — for (typename LeafManagerT::LeafRange::Iterator leaf=range.begin(); leaf; ++leaf)
394   Цикл — for (typename OutLeafT::ValueOnIter value=leaf->beginValueOn(); value; ++value)
395     Вызывает value.setValue(OperatorT::result(mMap, mAcc, value.getCoord()))
```

<a id="sym-1872072"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 426 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Cpt(const InGridType & grid,InterruptT * interrupt=nullptr)
```

AST · строки 426–429

```
426 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
428 Пустое тело функции.
```

<a id="sym-1872073"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 431 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Cpt(const InGridType & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 431–434

```
431 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
433 Пустое тело функции.
```

<a id="sym-1872074"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Cpt::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 436 · function

```
OutGridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Cpt::process(bool threaded=true,bool useWorldTransform=true)
```

AST · строки 436–442

```
438 Объявляет — Functor functor(mInputGrid, mMask, threaded, useWorldTransform, mInterrupt);
439 Вызывает processTypedMap(mInputGrid.transform(), functor)
440 Если (functor.mOutputGrid)
440   Вызывает functor.mOutputGrid->setVectorType(VEC_CONTRAVARIANT_ABSOLUTE)
441 Возвращает functor.mOutputGrid
```

<a id="sym-1872075"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Cpt::IsOpT::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 449 · function

```
OutGridType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::Cpt::IsOpT::result(const MapT & map,const AccT & acc,const Coord & xyz)
```

AST · строки 449–452

```
451 Возвращает math::CPT<MapT, math::CD_2ND>::result(map, acc, xyz)
```

<a id="sym-1872076"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Cpt::WsOpT::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 458 · function

```
OutGridType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::Cpt::WsOpT::result(const MapT & map,const AccT & acc,const Coord & xyz)
```

AST · строки 458–461

```
460 Возвращает math::CPT_RANGE<MapT, math::CD_2ND>::result(map, acc, xyz)
```

<a id="sym-1872077"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 465 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Functor::Functor(const InGridType & grid,const MaskGridType * mask,bool threaded,bool worldspace,InterruptT * interrupt)
```

AST · строки 465–472

```
467 Инициализирует — : mThreaded(threaded) , mWorldSpace(worldspace) , mInputGrid(grid) , mInterrupt(interrupt) , mMask(mask)
472 Пустое тело функции.
```

<a id="sym-1872078"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 475 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Cpt::Functor::operator ()(const MapT & map)
```

AST · строки 475–486

```
477 Если (mWorldSpace)
478   Объявляет — gridop::GridOperator<InGridType, MaskGridType, OutGridType, MapT, WsOpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt, /*densify=*/false);
480   Записывает в mOutputGrid значение op.process(mThreaded)
481 Иначе
482   Объявляет — gridop::GridOperator<InGridType, MaskGridType, OutGridType, MapT, IsOpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt, /*densify=*/false);
484   Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872079"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Curl::Curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 514 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Curl::Curl(const GridT & grid,InterruptT * interrupt=nullptr)
```

AST · строки 514–517

```
514 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
516 Пустое тело функции.
```

<a id="sym-1872080"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Curl::Curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 519 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Curl::Curl(const GridT & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 519–522

```
519 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
521 Пустое тело функции.
```

<a id="sym-1872081"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Curl::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 524 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Curl::process(bool threaded=true)
```

AST · строки 524–530

```
526 Объявляет — Functor functor(mInputGrid, mMask, threaded, mInterrupt);
527 Вызывает processTypedMap(mInputGrid.transform(), functor)
528 Если (functor.mOutputGrid)
528   Вызывает functor.mOutputGrid->setVectorType(VEC_COVARIANT)
529 Возвращает functor.mOutputGrid
```

<a id="sym-1872082"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Curl::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 535 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Curl::Functor::Functor(const GridT & grid,const MaskGridType * mask,bool threaded,InterruptT * interrupt)
```

AST · строки 535–537

```
536 Инициализирует — : mThreaded(threaded), mInputGrid(grid), mInterrupt(interrupt), mMask(mask)
537 Пустое тело функции.
```

<a id="sym-1872083"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Curl::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 540 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Curl::Functor::operator ()(const MapT & map)
```

AST · строки 540–546

```
542 Операция — typedef math::Curl<MapT, math::CD_2ND> OpT;
543 Объявляет — gridop::GridOperator<GridT, MaskGridType, GridT, MapT, OpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt);
545 Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872084"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 575 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Divergence(const InGridT & grid,InterruptT * interrupt=nullptr)
```

AST · строки 575–578

```
575 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
577 Пустое тело функции.
```

<a id="sym-1872085"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 580 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Divergence(const InGridT & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 580–583

```
580 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
582 Пустое тело функции.
```

<a id="sym-1872086"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Divergence::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 585 · function

```
OutGridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Divergence::process(bool threaded=true)
```

AST · строки 585–596

```
587 Если (mInputGrid.getGridClass() == GRID_STAGGERED)
588   Объявляет — Functor<math::FD_1ST> functor(mInputGrid, mMask, threaded, mInterrupt);
589   Вызывает processTypedMap(mInputGrid.transform(), functor)
590   Возвращает functor.mOutputGrid
591 Иначе
592   Объявляет — Functor<math::CD_2ND> functor(mInputGrid, mMask, threaded, mInterrupt);
593   Вызывает processTypedMap(mInputGrid.transform(), functor)
594   Возвращает functor.mOutputGrid
```

<a id="sym-1872087"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 602 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Functor::Functor(const InGridT & grid,const MaskGridType * mask,bool threaded,InterruptT * interrupt)
```

AST · строки 602–604

```
603 Инициализирует — : mThreaded(threaded), mInputGrid(grid), mInterrupt(interrupt), mMask(mask)
604 Пустое тело функции.
```

<a id="sym-1872088"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 607 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Divergence::Functor::operator ()(const MapT & map)
```

AST · строки 607–613

```
609 Операция — typedef math::Divergence<MapT, DiffScheme> OpT;
610 Объявляет — gridop::GridOperator<InGridType, MaskGridType, OutGridType, MapT, OpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt);
612 Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872089"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 642 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Gradient(const InGridT & grid,InterruptT * interrupt=nullptr)
```

AST · строки 642–645

```
642 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
644 Пустое тело функции.
```

<a id="sym-1872090"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 647 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Gradient(const InGridT & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 647–650

```
647 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
649 Пустое тело функции.
```

<a id="sym-1872091"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Gradient::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 652 · function

```
OutGridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Gradient::process(bool threaded=true)
```

AST · строки 652–658

```
654 Объявляет — Functor functor(mInputGrid, mMask, threaded, mInterrupt);
655 Вызывает processTypedMap(mInputGrid.transform(), functor)
656 Если (functor.mOutputGrid)
656   Вызывает functor.mOutputGrid->setVectorType(VEC_COVARIANT)
657 Возвращает functor.mOutputGrid
```

<a id="sym-1872092"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 663 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Functor::Functor(const InGridT & grid,const MaskGridType * mask,bool threaded,InterruptT * interrupt)
```

AST · строки 663–665

```
664 Инициализирует — : mThreaded(threaded), mInputGrid(grid), mInterrupt(interrupt), mMask(mask)
665 Пустое тело функции.
```

<a id="sym-1872093"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 668 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Gradient::Functor::operator ()(const MapT & map)
```

AST · строки 668–674

```
670 Операция — typedef math::Gradient<MapT, math::CD_2ND> OpT;
671 Объявляет — gridop::GridOperator<InGridType, MaskGridType, OutGridType, MapT, OpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt);
673 Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872094"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 702 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Laplacian(const GridT & grid,InterruptT * interrupt=nullptr)
```

AST · строки 702–705

```
702 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
704 Пустое тело функции.
```

<a id="sym-1872095"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 707 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Laplacian(const GridT & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 707–710

```
707 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
709 Пустое тело функции.
```

<a id="sym-1872096"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 712 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::process(bool threaded=true)
```

AST · строки 712–718

```
714 Объявляет — Functor functor(mInputGrid, mMask, threaded, mInterrupt);
715 Вызывает processTypedMap(mInputGrid.transform(), functor)
716 Если (functor.mOutputGrid)
716   Вызывает functor.mOutputGrid->setVectorType(VEC_COVARIANT)
717 Возвращает functor.mOutputGrid
```

<a id="sym-1872097"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 723 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Functor::Functor(const GridT & grid,const MaskGridType * mask,bool threaded,InterruptT * interrupt)
```

AST · строки 723–724

```
723 Инициализирует — : mThreaded(threaded), mInputGrid(grid), mInterrupt(interrupt), mMask(mask)
724 Пустое тело функции.
```

<a id="sym-1872098"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 727 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Laplacian::Functor::operator ()(const MapT & map)
```

AST · строки 727–733

```
729 Операция — typedef math::Laplacian<MapT, math::CD_SECOND> OpT;
730 Объявляет — gridop::GridOperator<GridT, MaskGridType, GridT, MapT, OpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt);
732 Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872099"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::MeanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 761 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::MeanCurvature(const GridT & grid,InterruptT * interrupt=nullptr)
```

AST · строки 761–764

```
761 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
763 Пустое тело функции.
```

<a id="sym-1872100"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::MeanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 766 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::MeanCurvature(const GridT & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 766–769

```
766 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
768 Пустое тело функции.
```

<a id="sym-1872101"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 771 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::process(bool threaded=true)
```

AST · строки 771–777

```
773 Объявляет — Functor functor(mInputGrid, mMask, threaded, mInterrupt);
774 Вызывает processTypedMap(mInputGrid.transform(), functor)
775 Если (functor.mOutputGrid)
775   Вызывает functor.mOutputGrid->setVectorType(VEC_COVARIANT)
776 Возвращает functor.mOutputGrid
```

<a id="sym-1872102"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 782 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::Functor::Functor(const GridT & grid,const MaskGridType * mask,bool threaded,InterruptT * interrupt)
```

AST · строки 782–783

```
782 Инициализирует — : mThreaded(threaded), mInputGrid(grid), mInterrupt(interrupt), mMask(mask)
783 Пустое тело функции.
```

<a id="sym-1872103"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 786 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeanCurvature::Functor::operator ()(const MapT & map)
```

AST · строки 786–792

```
788 Операция — typedef math::MeanCurvature<MapT, math::CD_SECOND, math::CD_2ND> OpT;
789 Объявляет — gridop::GridOperator<GridT, MaskGridType, GridT, MapT, OpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt);
791 Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872104"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 820 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Magnitude(const InGridType & grid,InterruptT * interrupt=nullptr)
```

AST · строки 820–823

```
820 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
822 Пустое тело функции.
```

<a id="sym-1872105"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 825 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Magnitude(const InGridType & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 825–828

```
825 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
827 Пустое тело функции.
```

<a id="sym-1872106"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 830 · function

```
OutGridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::process(bool threaded=true)
```

AST · строки 830–835

```
832 Объявляет — Functor functor(mInputGrid, mMask, threaded, mInterrupt);
833 Вызывает processTypedMap(mInputGrid.transform(), functor)
834 Возвращает functor.mOutputGrid
```

<a id="sym-1872107"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::OpT::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 842 · function

```
OutGridType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::OpT::result(const MapT &,const AccT & acc,const Coord & xyz)
```

AST · строки 842–842

```
842 Возвращает acc.getValue(xyz).length()
```

<a id="sym-1872108"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 846 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Functor::Functor(const InGridT & grid,const MaskGridType * mask,bool threaded,InterruptT * interrupt)
```

AST · строки 846–848

```
847 Инициализирует — : mThreaded(threaded), mInputGrid(grid), mInterrupt(interrupt), mMask(mask)
848 Пустое тело функции.
```

<a id="sym-1872109"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 851 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Magnitude::Functor::operator ()(const MapT & map)
```

AST · строки 851–856

```
853 Объявляет — gridop::GridOperator<InGridType, MaskGridType, OutGridType, MapT, OpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt, /*densify=*/false);
855 Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872110"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 884 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Normalize(const GridT & grid,InterruptT * interrupt=nullptr)
```

AST · строки 884–887

```
884 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(nullptr)
886 Пустое тело функции.
```

<a id="sym-1872111"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 889 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Normalize(const GridT & grid,const MaskGridType & mask,InterruptT * interrupt=nullptr)
```

AST · строки 889–892

```
889 Инициализирует — : mInputGrid(grid), mInterrupt(interrupt), mMask(&mask)
891 Пустое тело функции.
```

<a id="sym-1872112"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Normalize::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 894 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Normalize::process(bool threaded=true)
```

AST · строки 894–907

```
896 Объявляет — Functor functor(mInputGrid, mMask, threaded, mInterrupt);
897 Вызывает processTypedMap(mInputGrid.transform(), functor)
898 Если (typename GridT::Ptr outGrid = functor.mOutputGrid)
899   Объявляет — const VecType vecType = mInputGrid.getVectorType();
900   Если (vecType == VEC_COVARIANT)
901     Вызывает outGrid->setVectorType(VEC_COVARIANT_NORMALIZE)
902   Иначе
903     Вызывает outGrid->setVectorType(vecType)
906 Возвращает functor.mOutputGrid
```

<a id="sym-1872113"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Normalize::OpT::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 914 · function

```
OutGridType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::Normalize::OpT::result(const MapT &,const AccT & acc,const Coord & xyz)
```

AST · строки 914–919

```
916 Объявляет — typename OutGridType::ValueType vec = acc.getValue(xyz);
917 Если ( !vec.normalize() )
917   Вызывает vec.setZero()
918 Возвращает vec
```

<a id="sym-1872114"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Functor::Functor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 923 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Functor::Functor(const GridT & grid,const MaskGridType * mask,bool threaded,InterruptT * interrupt)
```

AST · строки 923–924

```
923 Инициализирует — : mThreaded(threaded), mInputGrid(grid), mInterrupt(interrupt), mMask(mask)
924 Пустое тело функции.
```

<a id="sym-1872115"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Functor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 927 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Normalize::Functor::operator ()(const MapT & map)
```

AST · строки 927–932

```
929 Объявляет — gridop::GridOperator<GridT, MaskGridType, GridT, MapT, OpT, InterruptT> op(mInputGrid, mMask, map, mInterrupt, /*densify=*/false);
931 Записывает в mOutputGrid значение op.process(mThreaded)
```

<a id="sym-1872116"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 952 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::cpt(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 952–956

```
954 Объявляет — Cpt<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
955 Возвращает op.process(threaded)
```

<a id="sym-1872117"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 960 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::cpt(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 960–964

```
962 Объявляет — Cpt<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
963 Возвращает op.process(threaded)
```

<a id="sym-1872118"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 968 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::curl(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 968–972

```
970 Объявляет — Curl<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
971 Возвращает op.process(threaded)
```

<a id="sym-1872119"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::curl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 976 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::curl(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 976–980

```
978 Объявляет — Curl<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
979 Возвращает op.process(threaded)
```

<a id="sym-1872120"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 984 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::divergence(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 984–989

```
986 Объявляет — Divergence<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
988 Возвращает op.process(threaded)
```

<a id="sym-1872121"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::divergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 993 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::divergence(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 993–997

```
995 Объявляет — Divergence<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
996 Возвращает op.process(threaded)
```

<a id="sym-1872122"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1001 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::gradient(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 1001–1006

```
1003 Объявляет — Gradient<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
1005 Возвращает op.process(threaded)
```

<a id="sym-1872123"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1010 · function

```
ScalarToVectorConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::gradient(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 1010–1014

```
1012 Объявляет — Gradient<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
1013 Возвращает op.process(threaded)
```

<a id="sym-1872124"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1018 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::laplacian(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 1018–1023

```
1020 Объявляет — Laplacian<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
1022 Возвращает op.process(threaded)
```

<a id="sym-1872125"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1027 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::laplacian(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 1027–1031

```
1029 Объявляет — Laplacian<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
1030 Возвращает op.process(threaded)
```

<a id="sym-1872126"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1035 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 1035–1040

```
1037 Объявляет — MeanCurvature<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
1039 Возвращает op.process(threaded)
```

<a id="sym-1872127"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1044 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meanCurvature(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 1044–1048

```
1046 Объявляет — MeanCurvature<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
1047 Возвращает op.process(threaded)
```

<a id="sym-1872128"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1052 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::magnitude(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 1052–1057

```
1054 Объявляет — Magnitude<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
1056 Возвращает op.process(threaded)
```

<a id="sym-1872129"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::magnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1061 · function

```
VectorToScalarConverter<GridType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::magnitude(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 1061–1065

```
1063 Объявляет — Magnitude<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
1064 Возвращает op.process(threaded)
```

<a id="sym-1872130"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1069 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::normalize(const GridType & grid,bool threaded,InterruptT * interrupt)
```

AST · строки 1069–1074

```
1071 Объявляет — Normalize<GridType, typename gridop::ToMaskGrid<GridType>::Type, InterruptT> op(grid, interrupt);
1073 Возвращает op.process(threaded)
```

<a id="sym-1872131"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridOperators.h, строка 1078 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::normalize(const GridType & grid,const MaskT & mask,bool threaded,InterruptT * interrupt)
```

AST · строки 1078–1082

```
1080 Объявляет — Normalize<GridType, MaskT, InterruptT> op(grid, mask, interrupt);
1081 Возвращает op.process(threaded)
```

<a id="sym-1872132"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 55 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch(const GridType & inGrid,GridType & outGrid,Interrupter & interrupter)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872175)

<a id="sym-1872133"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 80 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch(const GridType & inGrid,GridType & outGrid)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872176)

<a id="sym-1872134"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::TileSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 101 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::TileSampler(const CoordBBox & b,const ValueT & tileVal,bool on)
```

AST · строки 101–106

```
101 Инициализирует — : mBBox(b.min().asVec3d(), b.max().asVec3d()), mVal(tileVal), mActive(on), mEmpty(false)
104 Вызывает mBBox.expand(-this->radius())
105 Записывает в mEmpty значение mBBox.empty()
```

<a id="sym-1872135"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 108 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::sample(const TreeT & inTree,const Vec3R & inCoord,ValueT & result) const
```

AST · строки 108–112

```
110 Если (!mEmpty && mBBox.isInside(inCoord))
110   Записывает в result значение mVal
110   Возвращает mActive
111 Возвращает Sampler::sample(inTree, inCoord, result)
```

<a id="sym-1872136"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::TileSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 126 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::TileSampler(const CoordBBox &,const typename TreeT::ValueType &,bool)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1872137"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::TileSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 134 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::internal::TileSampler::TileSampler(const CoordBBox &,const typename TreeT::ValueType &,bool)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1872138"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::GridResampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 168 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::GridResampler()
```

AST · строки 168–168

```
168 Инициализирует — : mThreaded(true), mTransformTiles(true)
168 Пустое тело функции.
```

<a id="sym-1872139"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::~GridResampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 169 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::~GridResampler()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1872140"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::GridResampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 171 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::GridResampler(const GridResampler &)
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872141"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 172 · prototype

```
GridResampler & openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::operator =(const GridResampler &)
```

Явное объявление · строки 172–172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1872142"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setThreaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 175 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setThreaded(bool b)
```

Выполняет присваивание mThreaded из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в mThreaded значение b
```

<a id="sym-1872143"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::threaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 177 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::threaded() const
```

AST · строки 177–177

```
177 Возвращает mThreaded
```

<a id="sym-1872144"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setTransformTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 179 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setTransformTiles(bool b)
```

Выполняет присваивание mTransformTiles из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в mTransformTiles значение b
```

<a id="sym-1872145"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 181 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformTiles() const
```

AST · строки 181–181

```
181 Возвращает mTransformTiles
```

<a id="sym-1872146"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 186 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setInterrupter(InterrupterType &)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872180)

Комментарий исходника

```
@brief Allow processing to be aborted by providing an interrupter object.
The interrupter will be queried periodically during processing.
@see util/NullInterrupter.h for interrupter interface requirements.
```

<a id="sym-1872147"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 189 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformGrid(const Transformer &,const GridT & inGrid,GridT & outGrid) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872181)

<a id="sym-1872148"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::applyTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 194 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::applyTransform(const Transformer &,const GridT & inGrid,GridT & outGrid) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872192)

<a id="sym-1872149"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::interrupt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 196 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::interrupt() const
```

AST · строки 196–196

```
196 Возвращает mInterrupt && mInterrupt()
```

<a id="sym-1872150"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 200 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformBBox(const Transformer &,const CoordBBox & inBBox,const InTreeT & inTree,OutTreeT & outTree,const InterruptFunc &,const Sampler &=Sampler ())
```

[Разбор связанной реализации](symbols-1873.md#sym-1872193)

<a id="sym-1872151"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 238 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer(const Mat4R & xform)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872177)

<a id="sym-1872152"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 239 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer(const Vec3R & pivot,const Vec3R & scale,const Vec3R & rotate,const Vec3R & translate,const std::string & xformOrder="tsr",const std::string & rotationOrder="zyx")
```

[Разбор связанной реализации](symbols-1873.md#sym-1872178)

<a id="sym-1872153"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::~GridTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 246 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::~GridTransformer()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872154"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 248 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer(const GridTransformer &)
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872155"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 249 · prototype

```
GridTransformer & openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::operator =(const GridTransformer &)
```

Явное объявление · строки 249–249

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1872156"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::getTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 251 · function

```
const Mat4R & openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::getTransform() const
```

Границы Ctags · строки 251–251

```
251 Возвращает mTransform
```

<a id="sym-1872157"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::transformGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 254 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::transformGrid(const GridT & inGrid,GridT & outGrid) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872182)

<a id="sym-1872158"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 259 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::init(const Vec3R & pivot,const Vec3R & scale,const Vec3R & rotate,const Vec3R & translate,const std::string & xformOrder,const std::string & rotOrder)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872179)

<a id="sym-1872159"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::local_util::decompose

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 283 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::local_util::decompose(const math::Mat4<T> & m,math::Vec3<T> & scale,math::Vec3<T> & rotate,math::Vec3<T> & translate)
```

AST · строки 283–356

```
286 Если (!math::isAffine(m))
286   Возвращает DECOMP_INVALID
289 Записывает в translate значение m.getTranslation()
291 Объявляет — const math::Mat3<T> xform = m.getMat3();
293 Объявляет — const math::Vec3<T> unsignedScale( (math::Vec3<T>(1, 0, 0) * xform).length(), (math::Vec3<T>(0, 1, 0) * xform).length(), (math::Vec3<T>(0, 0, 1) * xform).length());
298 Объявляет — const bool hasUniformScale = unsignedScale.eq(math::Vec3<T>(unsignedScale[0]));
300 Объявляет — bool hasRotation = false;
301 Объявляет — bool validDecomposition = false;
303 Объявляет — T minAngle = std::numeric_limits<T>::max();
307 Цикл — for (size_t n = 0; n < 8; ++n)
308   Объявляет — const math::Vec3<T> signedScale( n & 0x1 ? -unsignedScale.x() : unsignedScale.x(), n & 0x2 ? -unsignedScale.y() : unsignedScale.y(), n & 0x4 ? -unsignedScale.z() : unsignedScale.z());
314   Объявляет — const math::Mat3<T> mat = xform * math::scale<math::Mat3<T> >(signedScale).inverse();
315   Если (mat.det() < T(0.0))
315     Переходит к следующей итерации — continue;
317   Объявляет — const math::Vec3<T> tmpAngle = math::eulerAngles(mat, math::XYZ_ROTATION);
319   Объявляет — const math::Mat3<T> rebuild = math::rotation<math::Mat3<T> >(math::Vec3<T>(0, 0, 1), tmpAngle.z()) * math::rotation<math::Mat3<T> >(math::Vec3<T>(0, 1, 0), tmpAngle.y()) * math::rotation<math::Mat3<T> >(math::Vec3<T>(1, 0, 0), tmpAngle.x()) * math::scale<math::Mat3<T> >(signedScale);
325   Если (xform.eq(rebuild))
327     Объявляет — const T maxAngle = std::max(std::abs(tmpAngle[0]), std::max(std::abs(tmpAngle[1]), std::abs(tmpAngle[2])));
330     Если (!(minAngle < maxAngle))
332       Записывает в minAngle значение maxAngle
333       Записывает в rotate значение tmpAngle
334       Записывает в scale значение signedScale
336       Записывает в hasRotation значение !rotate.eq(math::Vec3<T>::zero())
337       Записывает в validDecomposition значение true
339       Если (hasUniformScale || !hasRotation)
341         Выходит из ближайшего цикла или switch — break;
347 Если (!validDecomposition)
349   Возвращает DECOMP_INVALID
351 Если (hasRotation && !hasUniformScale)
353   Возвращает DECOMP_VALID
355 Возвращает DECOMP_UNIQUE
```

<a id="sym-1872160"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::MatrixTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 369 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::MatrixTransform()
```

AST · строки 369–369

```
369 Инициализирует — : mat(Mat4R::identity()), invMat(Mat4R::identity())
369 Пустое тело функции.
```

<a id="sym-1872161"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::MatrixTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 370 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::MatrixTransform(const Mat4R & xform)
```

AST · строки 370–370

```
370 Инициализирует — : mat(xform), invMat(xform.inverse())
370 Пустое тело функции.
```

<a id="sym-1872162"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::isAffine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 372 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::isAffine() const
```

Возвращает результат math::isAffine с аргументами mat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает math::isAffine(mat)
```

<a id="sym-1872163"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 374 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::transform(const Vec3R & pos) const
```

Возвращает результат mat.transformH с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает mat.transformH(pos)
```

<a id="sym-1872164"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::invTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 376 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::MatrixTransform::invTransform(const Vec3R & pos) const
```

Возвращает результат invMat.transformH с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–376

```
376 Возвращает invMat.transformH(pos)
```

<a id="sym-1872165"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::ABTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 394 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::ABTransform(const math::Transform & aXform,const math::Transform & bXform)
```

AST · строки 394–399

```
394 Инициализирует — : mAXform(aXform), mBXform(bXform), mIsAffine(mAXform.isLinear() && mBXform.isLinear()), mIsIdentity(mIsAffine && mAXform == mBXform)
399 Пустое тело функции.
```

<a id="sym-1872166"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::isAffine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 401 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::isAffine() const
```

AST · строки 401–401

```
401 Возвращает mIsAffine
```

<a id="sym-1872167"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::isIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 403 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::isIdentity() const
```

AST · строки 403–403

```
403 Возвращает mIsIdentity
```

<a id="sym-1872168"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 405 · function

```
openvdb::Vec3R openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::transform(const openvdb::Vec3R & pos) const
```

AST · строки 405–408

```
407 Возвращает mBXform.worldToIndex(mAXform.indexToWorld(pos))
```

<a id="sym-1872169"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::invTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 410 · function

```
openvdb::Vec3R openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::invTransform(const openvdb::Vec3R & pos) const
```

AST · строки 410–413

```
412 Возвращает mAXform.worldToIndex(mBXform.indexToWorld(pos))
```

<a id="sym-1872170"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::getA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 415 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::getA() const
```

Границы Ctags · строки 415–415

```
415 Возвращает mAXform
```

<a id="sym-1872171"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::getB

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 416 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::ABTransform::getB() const
```

Границы Ctags · строки 416–416

```
416 Возвращает mBXform
```

<a id="sym-1872172"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doResampleToMatch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 433 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::doResampleToMatch(const GridType & inGrid,GridType & outGrid,Interrupter & interrupter)
```

AST · строки 433–461

```
435 Объявляет — ABTransform xform(inGrid.transform(), outGrid.transform());
437 Если (Sampler::consistent() && xform.isIdentity())
440   Вызывает outGrid.setTree(inGrid.tree().copy())
441 Иначе
441   Если (xform.isAffine())
445     Объявляет — Mat4R mat = xform.getA().baseMap()->getAffineMap()->getMat4() * ( xform.getB().baseMap()->getAffineMap()->getMat4().inverse() );
448     Объявляет — GridTransformer transformer(mat);
449     Вызывает transformer.setInterrupter(interrupter)
452     Вызывает transformer.transformGrid<Sampler>(inGrid, outGrid)
453   Иначе
456     Объявляет — GridResampler resampler;
457     Вызывает resampler.setInterrupter(interrupter)
459     Вызывает resampler.transformGrid<Sampler>(xform, inGrid, outGrid)
```

<a id="sym-1872173"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::HalfWidthOp::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 466 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::HalfWidthOp::eval(const ValueType & background,const Vec3d & voxelSize)
```

AST с фрагментами · строки 466–472

```
468 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN ValueType result(background * (1.0 / voxelSize[0]));
470 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return result;
```

<a id="sym-1872174"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::HalfWidthOp::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 477 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::HalfWidthOp::eval(const bool & background,const Vec3d &)
```

AST · строки 477–480

```
479 Возвращает background
```

<a id="sym-1872175"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 486 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch(const GridType & inGrid,GridType & outGrid,Interrupter & interrupter)
```

AST · строки 486–526

```
488 Если (inGrid.getGridClass() == GRID_LEVEL_SET)
491   Если (inGrid.constTransform() == outGrid.constTransform())
494     Вызывает outGrid.setTree(inGrid.tree().copy())
495     Завершает вызов без значения
500   Операция — using ValueT = typename GridType::ValueType;
501   Объявляет — const bool outIsLevelSet = outGrid.getGridClass() == openvdb::GRID_LEVEL_SET;
503   Объявляет — const ValueT halfWidth = outIsLevelSet ? HalfWidthOp<ValueT>::eval(outGrid.background(), outGrid.voxelSize()) : HalfWidthOp<ValueT>::eval(inGrid.background(), inGrid.voxelSize());
507   Объявляет — typename GridType::Ptr tempGrid;
508   Защищённый блок — try
509     Записывает в tempGrid значение doLevelSetRebuild(inGrid, /*iso=*/zeroVal<ValueT>(), /*exWidth=*/halfWidth, /*inWidth=*/halfWidth, &outGrid.constTransform(), &interrupter)
512     Обработчик исключения — catch (TypeError&)
516       Вызывает tempGrid.reset()
518   Если (tempGrid)
519     Вызывает outGrid.setTree(tempGrid->treePtr())
520     Завершает вызов без значения
525 Вызывает doResampleToMatch<Sampler>(inGrid, outGrid, interrupter)
```

<a id="sym-1872176"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 531 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::resampleToMatch(const GridType & inGrid,GridType & outGrid)
```

AST · строки 531–535

```
533 Объявляет — util::NullInterrupter interrupter;
534 Вызывает resampleToMatch<Sampler>(inGrid, outGrid, interrupter)
```

<a id="sym-1872177"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 542 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer(const Mat4R & xform)
```

AST · строки 542–555

```
542 Инициализирует — : mPivot(0, 0, 0), mMipLevels(0, 0, 0), mTransform(xform), mPreScaleTransform(Mat4R::identity()), mPostScaleTransform(Mat4R::identity())
549 Объявляет — Vec3R scale, rotate, translate;
550 Если (local_util::decompose(mTransform, scale, rotate, translate))
553   Вызывает init(mPivot, scale, rotate, translate, "rst", "zyx")
```

<a id="sym-1872178"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 559 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::GridTransformer(const Vec3R & pivot,const Vec3R & scale,const Vec3R & rotate,const Vec3R & translate,const std::string & xformOrder,const std::string & rotOrder)
```

AST · строки 559–569

```
562 Инициализирует — : mPivot(0, 0, 0), mMipLevels(0, 0, 0), mPreScaleTransform(Mat4R::identity()), mPostScaleTransform(Mat4R::identity())
568 Вызывает init(pivot, scale, rotate, translate, xformOrder, rotOrder)
```

<a id="sym-1872179"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 576 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::init(const Vec3R & pivot,const Vec3R & scale,const Vec3R & rotate,const Vec3R & translate,const std::string & xformOrder,const std::string & rotOrder)
```

AST · строки 576–674

```
581 Если (xformOrder.size() != 3)
582   Вызывает OPENVDB_THROW(ValueError, "invalid transform order (" + xformOrder + ")")
584 Если (rotOrder.size() != 3)
585   Вызывает OPENVDB_THROW(ValueError, "invalid rotation order (" + rotOrder + ")")
588 Записывает в mPivot значение pivot
593 Объявляет — Vec3R scaleRemainder = scale;
594 Цикл — for (int i = 0; i < 3; ++i)
595   Объявляет — double s = std::fabs(scale(i));
596   Если (s < 0.5)
597     Записывает в mMipLevels(i) значение int(std::floor(-std::log(s)/std::log(2.0)))
598     Записывает в scaleRemainder(i) значение scale(i) * (1 << mMipLevels(i))
607 Записывает в mTransform значение mPreScaleTransform = mPostScaleTransform = Mat4R::identity()
608 Объявляет — Mat4R* remainder = &mPostScaleTransform;
609 Объявляет — int rpos, spos, tpos;
610 Записывает в rpos значение spos = tpos = 3
611 Цикл — for (int ix = 2; ix >= 0; --ix)
612   Выбор ветви — switch (xformOrder[ix])
614     Ветка 'r'
615       Записывает в rpos значение ix
616       Вызывает mTransform.preTranslate(pivot)
617       Вызывает remainder->preTranslate(pivot)
619       Объявляет — int xpos, ypos, zpos;
620       Записывает в xpos значение ypos = zpos = 3
621       Цикл — for (int ir = 2; ir >= 0; --ir)
622         Выбор ветви — switch (rotOrder[ir])
623           Ветка 'x'
624             Записывает в xpos значение ir
625             Вызывает mTransform.preRotate(math::X_AXIS, rotate.x())
626             Вызывает remainder->preRotate(math::X_AXIS, rotate.x())
627             Выходит из ближайшего цикла или switch — break;
628           Ветка 'y'
629             Записывает в ypos значение ir
630             Вызывает mTransform.preRotate(math::Y_AXIS, rotate.y())
631             Вызывает remainder->preRotate(math::Y_AXIS, rotate.y())
632             Выходит из ближайшего цикла или switch — break;
633           Ветка 'z'
634             Записывает в zpos значение ir
635             Вызывает mTransform.preRotate(math::Z_AXIS, rotate.z())
636             Вызывает remainder->preRotate(math::Z_AXIS, rotate.z())
637             Выходит из ближайшего цикла или switch — break;
642       Если (xpos > 2 || ypos > 2 || zpos > 2)
643         Вызывает OPENVDB_THROW(ValueError, "invalid rotation order (" + rotOrder + ")")
646       Вызывает mTransform.preTranslate(-pivot)
647       Вызывает remainder->preTranslate(-pivot)
648       Выходит из ближайшего цикла или switch — break;
650     Ветка 's'
651       Записывает в spos значение ix
652       Вызывает mTransform.preTranslate(pivot)
653       Вызывает mTransform.preScale(scale)
654       Вызывает mTransform.preTranslate(-pivot)
656       Вызывает remainder->preTranslate(pivot)
657       Вызывает remainder->preScale(scaleRemainder)
658       Вызывает remainder->preTranslate(-pivot)
659       Записывает в remainder значение &mPreScaleTransform
660       Выходит из ближайшего цикла или switch — break;
662     Ветка 't'
663       Записывает в tpos значение ix
664       Вызывает mTransform.preTranslate(translate)
665       Вызывает remainder->preTranslate(translate)
666       Выходит из ближайшего цикла или switch — break;
671 Если (tpos > 2 || rpos > 2 || spos > 2)
672   Вызывает OPENVDB_THROW(ValueError, "invalid transform order (" + xformOrder + ")")
```

<a id="sym-1872180"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 682 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::setInterrupter(InterrupterType & interrupter)
```

AST · строки 682–686

```
684 Записывает в mInterrupt значение std::bind(&InterrupterType::wasInterrupted, /*this=*/&interrupter, /*percent=*/-1)
```

<a id="sym-1872181"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 691 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformGrid(const Transformer & xform,const GridT & inGrid,GridT & outGrid) const
```

AST · строки 691–696

```
694 Вызывает tools::changeBackground(outGrid.tree(), inGrid.background())
695 Вызывает applyTransform<Sampler>(xform, inGrid, outGrid)
```

<a id="sym-1872182"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::transformGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 701 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridTransformer::transformGrid(const GridT & inGrid,GridT & outGrid) const
```

AST · строки 701–757

```
703 Вызывает tools::changeBackground(outGrid.tree(), inGrid.background())
705 Если (!Sampler::mipmap() || mMipLevels == Vec3i::zero())
707   Объявляет — const MatrixTransform xform(mTransform);
708   Вызывает applyTransform<Sampler>(xform, inGrid, outGrid)
710 Иначе
711   Объявляет — bool firstPass = true;
712   Объявляет — const typename GridT::ValueType background = inGrid.background();
713   Объявляет — typename GridT::Ptr tempGrid = GridT::create(background);
715   Если (!mPreScaleTransform.eq(Mat4R::identity()))
716     Записывает в firstPass значение false
719     Объявляет — const MatrixTransform xform(mPreScaleTransform);
720     Вызывает applyTransform<Sampler>(xform, inGrid, *tempGrid)
725   Объявляет — Vec3i count = mMipLevels;
726   Цикл с условием — while (count != Vec3i::zero())
727     Объявляет — MatrixTransform xform;
728     Вызывает xform.mat.setTranslation(mPivot)
729     Вызывает xform.mat.preScale(Vec3R( count.x() ? .5 : 1, count.y() ? .5 : 1, count.z() ? .5 : 1))
731     Вызывает xform.mat.preTranslate(-mPivot)
732     Записывает в xform.invMat значение xform.mat.inverse()
734     Если (firstPass)
735       Записывает в firstPass значение false
737       Вызывает applyTransform<Sampler>(xform, inGrid, *tempGrid)
738     Иначе
741       Объявляет — typename GridT::Ptr destGrid = GridT::create(background);
742       Вызывает applyTransform<Sampler>(xform, *tempGrid, *destGrid)
743       Вызывает tempGrid.swap(destGrid)
746     Записывает в count значение math::maxComponent(count - 1, Vec3i::zero())
750   Если (!mPostScaleTransform.eq(Mat4R::identity()))
751     Объявляет — const MatrixTransform xform(mPostScaleTransform);
752     Вызывает applyTransform<Sampler>(xform, *tempGrid, outGrid)
753   Иначе
754     Вызывает outGrid.setTree(tempGrid->treePtr())
```

<a id="sym-1872183"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::RangeProcessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 774 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::RangeProcessor(const Transformer & xform,const CoordBBox & b,const TreeT & inT,TreeT & outT)
```

AST · строки 774–777

```
774 Инициализирует — : mIsRoot(true), mXform(xform), mBBox(b), mInTree(inT), mOutTree(&outT), mInAcc(mInTree), mOutAcc(*mOutTree)
777 Пустое тело функции.
```

<a id="sym-1872184"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::RangeProcessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 779 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::RangeProcessor(const Transformer & xform,const CoordBBox & b,const TreeT & inTree)
```

AST · строки 779–783

```
779 Инициализирует — : mIsRoot(false), mXform(xform), mBBox(b), mInTree(inTree), mOutTree(new TreeT(inTree.background())), mInAcc(mInTree), mOutAcc(*mOutTree)
783 Пустое тело функции.
```

<a id="sym-1872185"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::~RangeProcessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 785 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::~RangeProcessor()
```

AST · строки 785–785

```
785 Если (!mIsRoot)
785   Операция — delete mOutTree
```

<a id="sym-1872186"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::RangeProcessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 788 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::RangeProcessor(RangeProcessor & other,tbb::split)
```

AST · строки 788–797

```
788 Инициализирует — : mIsRoot(false), mXform(other.mXform), mBBox(other.mBBox), mInTree(other.mInTree), mOutTree(new TreeT(mInTree.background())), mInAcc(mInTree), mOutAcc(*mOutTree), mInterrupt(other.mInterrupt)
797 Пустое тело функции.
```

<a id="sym-1872187"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::setInterrupt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 799 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::setInterrupt(const InterruptFunc & f)
```

Выполняет присваивание mInterrupt из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 799–799

```
799 Записывает в mInterrupt значение f
```

<a id="sym-1872188"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 802 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::operator ()(const LeafRange & r)
```

AST · строки 802–818

```
804 Цикл — for (LeafRange it(r); it.test(); ++it)
805   Если (interrupt())
805     Выходит из ближайшего цикла или switch — break;
806   Объявляет — LeafIterT i = it.iterator();
807   Объявляет — CoordBBox bbox(i->origin(), i->origin() + Coord(i->dim()));
808   Если (!mBBox.empty())
810     Записывает в bbox значение CoordBBox( Coord::maxComponent(bbox.min(), mBBox.min()), Coord::minComponent(bbox.max(), mBBox.max()))
814   Если (!bbox.empty())
815     Вызывает transformBBox<Sampler>(mXform, bbox, mInAcc, mOutAcc, mInterrupt)
```

<a id="sym-1872189"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 821 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::operator ()(const TileRange & r)
```

AST · строки 821–849

```
823 Цикл — for (TileRange it(r); it.test(); ++it)
824   Если (interrupt())
824     Выходит из ближайшего цикла или switch — break;
826   Объявляет — TileIterT i = it.iterator();
828   Если (!i.isTileValue())
828     Переходит к следующей итерации — continue;
829   Если (!i.isValueOn() && math::isApproxEqual(*i, mOutTree->background()))
829     Переходит к следующей итерации — continue;
831   Объявляет — CoordBBox bbox;
832   Вызывает i.getBoundingBox(bbox)
833   Если (!mBBox.empty())
835     Записывает в bbox значение CoordBBox( Coord::maxComponent(bbox.min(), mBBox.min()), Coord::minComponent(bbox.max(), mBBox.max()))
839   Если (!bbox.empty())
844     Объявляет — internal::TileSampler<Sampler, InTreeAccessor> sampler(bbox, i.getValue(), i.isValueOn());
846     Вызывает transformBBox(mXform, bbox, mInAcc, mOutAcc, mInterrupt, sampler)
```

<a id="sym-1872190"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 852 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::join(RangeProcessor & other)
```

AST · строки 852–855

```
854 Если (!interrupt())
854   Вызывает mOutTree->merge(*other.mOutTree)
```

<a id="sym-1872191"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::interrupt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 858 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::RangeProcessor::interrupt() const
```

AST · строки 858–858

```
858 Возвращает mInterrupt && mInterrupt()
```

<a id="sym-1872192"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::applyTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 876 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::applyTransform(const Transformer & xform,const GridT & inGrid,GridT & outGrid) const
```

AST · строки 876–931

```
879 Операция — using TreeT = typename GridT::TreeType;
880 Объявляет — const TreeT& inTree = inGrid.tree();
881 Объявляет — TreeT& outTree = outGrid.tree();
883 Операция — using RangeProc = RangeProcessor<Sampler, TreeT, Transformer>;
885 Объявляет — const GridClass gridClass = inGrid.getGridClass();
887 Если (gridClass != GRID_LEVEL_SET && mTransformTiles)
892   Объявляет — RangeProc proc(xform, CoordBBox(), inTree, outTree);
893   Вызывает proc.setInterrupt(mInterrupt)
895   Объявляет — typename RangeProc::TileIterT tileIter = inTree.cbeginValueAll();
896   Вызывает tileIter.setMaxDepth(tileIter.getLeafDepth() - 1)
897   Объявляет — typename RangeProc::TileRange tileRange(tileIter);
899   Если (mThreaded)
900     Вызывает tbb::parallel_reduce(tileRange, proc)
901   Иначе
902     Вызывает proc(tileRange)
906 Объявляет — CoordBBox clipBBox;
907 Если (gridClass == GRID_LEVEL_SET)
910   Записывает в clipBBox значение inGrid.evalActiveVoxelBoundingBox()
915 Объявляет — RangeProc proc(xform, clipBBox, inTree, outTree);
916 Вызывает proc.setInterrupt(mInterrupt)
918 Объявляет — typename RangeProc::LeafRange leafRange(inTree.cbeginLeaf());
920 Если (mThreaded)
921   Вызывает tbb::parallel_reduce(leafRange, proc)
922 Иначе
923   Вызывает proc(leafRange)
927 Если (gridClass == GRID_LEVEL_SET)
928   Вызывает tools::pruneLevelSet(outTree)
929   Вызывает tools::signedFloodFill(outTree)
```

<a id="sym-1872193"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/GridTransformer.h, строка 940 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::GridResampler::transformBBox(const Transformer & xform,const CoordBBox & bbox,const InTreeT & inTree,OutTreeT & outTree,const InterruptFunc & interrupt,const Sampler & sampler)
```

AST · строки 940–1037

```
948 Операция — using ValueT = typename OutTreeT::ValueType;
952 Объявляет — Vec3R inRMin(bbox.min().x(), bbox.min().y(), bbox.min().z()), inRMax(bbox.max().x()+1, bbox.max().y()+1, bbox.max().z()+1), outRMin = math::minComponent(xform.transform(inRMin), xform.transform(inRMax)), outRMax = math::maxComponent(xform.transform(inRMin), xform.transform(inRMax));
957 Цикл — for (int i = 0; i < 8; ++i)
958   Объявляет — Vec3R corner( i & 1 ? inRMax.x() : inRMin.x(), i & 2 ? inRMax.y() : inRMin.y(), i & 4 ? inRMax.z() : inRMin.z());
962   Записывает в outRMin значение math::minComponent(outRMin, xform.transform(corner))
963   Записывает в outRMax значение math::maxComponent(outRMax, xform.transform(corner))
965 Объявляет — Vec3i outMin = local_util::floorVec3(outRMin) - Sampler::radius(), outMax = local_util::ceilVec3(outRMax) + Sampler::radius();
969 Если (!xform.isAffine())
972   Объявляет — Vec3R xyz, inXYZ;
973   Объявляет — Coord outXYZ;
974   Объявляет — int &x = outXYZ.x(), &y = outXYZ.y(), &z = outXYZ.z();
975   Цикл — for (x = outMin.x(); x <= outMax.x(); ++x)
976     Если (interrupt && interrupt())
976       Выходит из ближайшего цикла или switch — break;
977     Записывает в xyz.x() значение x
978     Цикл — for (y = outMin.y(); y <= outMax.y(); ++y)
979       Если (interrupt && interrupt())
979         Выходит из ближайшего цикла или switch — break;
980       Записывает в xyz.y() значение y
981       Цикл — for (z = outMin.z(); z <= outMax.z(); ++z)
982         Записывает в xyz.z() значение z
983         Записывает в inXYZ значение xform.invTransform(xyz)
984         Объявляет — ValueT result;
985         Если (sampler.sample(inTree, inXYZ, result))
986           Вызывает outTree.setValueOn(outXYZ, result)
987         Иначе
989           Если (!outTree.isValueOn(outXYZ))
990             Вызывает outTree.setValueOff(outXYZ, result)
996 Иначе
999   Объявляет — const Vec3R translation = xform.invTransform(Vec3R(0, 0, 0)), deltaX = xform.invTransform(Vec3R(1, 0, 0)) - translation, deltaY = xform.invTransform(Vec3R(0, 1, 0)) - translation, deltaZ = xform.invTransform(Vec3R(0, 0, 1)) - translation;
1005   Ветка препроцессора — #if defined(__ICC)
1009     Объявляет — const Vec3R dummy = deltaX;
1014   Объявляет — Vec3R inStartX = xform.invTransform(Vec3R(outMin));
1015   Объявляет — Coord outXYZ;
1016   Объявляет — int &x = outXYZ.x(), &y = outXYZ.y(), &z = outXYZ.z();
1017   Цикл — for (x = outMin.x(); x <= outMax.x(); ++x, inStartX += deltaX)
1018     Если (interrupt && interrupt())
1018       Выходит из ближайшего цикла или switch — break;
1019     Объявляет — Vec3R inStartY = inStartX;
1020     Цикл — for (y = outMin.y(); y <= outMax.y(); ++y, inStartY += deltaY)
1021       Если (interrupt && interrupt())
1021         Выходит из ближайшего цикла или switch — break;
1022       Объявляет — Vec3R inXYZ = inStartY;
1023       Цикл — for (z = outMin.z(); z <= outMax.z(); ++z, inXYZ += deltaZ)
1024         Объявляет — ValueT result;
1025         Если (sampler.sample(inTree, inXYZ, result))
1026           Вызывает outTree.setValueOn(outXYZ, result)
1027         Иначе
1029           Если (!outTree.isValueOn(outXYZ))
1030             Вызывает outTree.setValueOff(outXYZ, result)
```

<a id="sym-1872194"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 67 · prototype

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::Sampler::name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1872195"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 68 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::tools::Sampler::radius()
```

Реализация для этой записи пока не установлена.

<a id="sym-1872196"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 69 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Sampler::mipmap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1872197"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 70 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Sampler::consistent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1872198"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::staggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 71 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Sampler::staggered()
```

Реализация для этой записи пока не установлена.

<a id="sym-1872199"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::order

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 72 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::Sampler::order()
```

Реализация для этой записи пока не установлена.

<a id="sym-1872200"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 79 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Sampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

Комментарий исходника

```
@brief Sample @a inTree at the floating-point index coordinate @a inCoord
and store the result in @a result.

@return @c true if the sampled value is active.
```

<a id="sym-1872201"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Sampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 86 · prototype

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::Sampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

Комментарий исходника

```
@brief Sample @a inTree at the floating-point index coordinate @a inCoord.

@return the reconstructed value
```

<a id="sym-1872202"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 99 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::name()
```

AST · строки 99–99

```
99 Возвращает "point"
```

<a id="sym-1872203"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 100 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::radius()
```

AST · строки 100–100

```
100 Возвращает 0
```

<a id="sym-1872204"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 101 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::mipmap()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1872205"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 102 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::consistent()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1872206"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::staggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 103 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::staggered()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1872207"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::order

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 104 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::order()
```

AST · строки 104–104

```
104 Возвращает 0
```

<a id="sym-1872208"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 110 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872282)

Комментарий исходника

```
@brief Sample @a inTree at the nearest neighbor to @a inCoord
and store the result in @a result.
@return @c true if the sampled value is active.
```

<a id="sym-1872209"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 116 · prototype

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872283)

Комментарий исходника

```
@brief Sample @a inTree at the nearest neighbor to @a inCoord
@return the reconstructed value
```

<a id="sym-1872210"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 122 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::name()
```

AST · строки 122–122

```
122 Возвращает "box"
```

<a id="sym-1872211"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 123 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::radius()
```

AST · строки 123–123

```
123 Возвращает 1
```

<a id="sym-1872212"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 124 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::mipmap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-1872213"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 125 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::consistent()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-1872214"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::staggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 126 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::staggered()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-1872215"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::order

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 127 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::order()
```

AST · строки 127–127

```
127 Возвращает 1
```

<a id="sym-1872216"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 133 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872289)

Комментарий исходника

```
@brief Trilinearly reconstruct @a inTree at @a inCoord
and store the result in @a result.
@return @c true if any one of the sampled values is active.
```

<a id="sym-1872217"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 139 · prototype

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872290)

Комментарий исходника

```
@brief Trilinearly reconstruct @a inTree at @a inCoord.
@return the reconstructed value
```

<a id="sym-1872218"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::getValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 144 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::getValues(ValueT (& data)[N][N][N],const TreeT & inTree,Coord ijk)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872284)

Комментарий исходника

```
@brief Import all eight values from @a inTree to support
tri-linear interpolation.
```

<a id="sym-1872219"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::probeValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 150 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::probeValues(ValueT (& data)[N][N][N],const TreeT & inTree,Coord ijk)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872285)

Комментарий исходника

```
@brief Import all eight values from @a inTree to support
tri-linear interpolation.
@return @c true if any of the eight values are active
```

<a id="sym-1872220"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::extrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 155 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::extrema(ValueT (& data)[N][N][N],ValueT & vMin,ValueT & vMax)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872286)

Комментарий исходника

```
@brief Find the minimum and maximum values of the eight cell
values in @ data.
```

<a id="sym-1872221"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::trilinearInterpolation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 159 · prototype

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::trilinearInterpolation(ValueT (& data)[N][N][N],const Vec3R & uvw)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872287)

Комментарий исходника

```
@return the tri-linear interpolation with the unit cell coordinates @a uvw
```

<a id="sym-1872222"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 165 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::name()
```

AST · строки 165–165

```
165 Возвращает "quadratic"
```

<a id="sym-1872223"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 166 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::radius()
```

AST · строки 166–166

```
166 Возвращает 1
```

<a id="sym-1872224"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 167 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::mipmap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 167–167

```
167 Возвращает true
```

<a id="sym-1872225"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 168 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::consistent()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–168

```
168 Возвращает false
```

<a id="sym-1872226"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::staggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 169 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::staggered()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-1872227"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::order

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 170 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::order()
```

AST · строки 170–170

```
170 Возвращает 2
```

<a id="sym-1872228"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 176 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872293)

Комментарий исходника

```
@brief Triquadratically reconstruct @a inTree at @a inCoord
and store the result in @a result.
@return @c true if any one of the sampled values is active.
```

<a id="sym-1872229"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 182 · prototype

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872294)

Комментарий исходника

```
@brief Triquadratically reconstruct @a inTree at to @a inCoord.
@return the reconstructed value
```

<a id="sym-1872230"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::triquadraticInterpolation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 185 · prototype

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::triquadraticInterpolation(ValueT (& data)[N][N][N],const Vec3R & uvw)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872291)

<a id="sym-1872231"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 199 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::name()
```

AST · строки 199–199

```
199 Возвращает "point"
```

<a id="sym-1872232"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 200 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::radius()
```

AST · строки 200–200

```
200 Возвращает 0
```

<a id="sym-1872233"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 201 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::mipmap()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–201

```
201 Возвращает false
```

<a id="sym-1872234"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 202 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::consistent()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1872235"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::staggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 203 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::staggered()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–203

```
203 Возвращает true
```

<a id="sym-1872236"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::order

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 204 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::order()
```

AST · строки 204–204

```
204 Возвращает 0
```

<a id="sym-1872237"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 210 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872295)

Комментарий исходника

```
@brief Sample @a inTree at the nearest neighbor to @a inCoord
and store the result in @a result.
@return true if the sampled value is active.
```

<a id="sym-1872238"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 216 · prototype

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872296)

Комментарий исходника

```
@brief Sample @a inTree at the nearest neighbor to @a inCoord
@return the reconstructed value
```

<a id="sym-1872239"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 222 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::name()
```

AST · строки 222–222

```
222 Возвращает "box"
```

<a id="sym-1872240"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 223 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::radius()
```

AST · строки 223–223

```
223 Возвращает 1
```

<a id="sym-1872241"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 224 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::mipmap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 224–224

```
224 Возвращает true
```

<a id="sym-1872242"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 225 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::consistent()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 225–225

```
225 Возвращает false
```

<a id="sym-1872243"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::staggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 226 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::staggered()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 226–226

```
226 Возвращает true
```

<a id="sym-1872244"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::order

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 227 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::order()
```

AST · строки 227–227

```
227 Возвращает 1
```

<a id="sym-1872245"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 233 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872297)

Комментарий исходника

```
@brief Trilinearly reconstruct @a inTree at @a inCoord
and store the result in @a result.
@return true if any one of the sampled value is active.
```

<a id="sym-1872246"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 239 · prototype

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872298)

Комментарий исходника

```
@brief Trilinearly reconstruct @a inTree at @a inCoord.
@return the reconstructed value
```

<a id="sym-1872247"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 245 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::name()
```

AST · строки 245–245

```
245 Возвращает "quadratic"
```

<a id="sym-1872248"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 246 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::radius()
```

AST · строки 246–246

```
246 Возвращает 1
```

<a id="sym-1872249"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 247 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::mipmap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 247–247

```
247 Возвращает true
```

<a id="sym-1872250"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 248 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::consistent()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–248

```
248 Возвращает false
```

<a id="sym-1872251"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::staggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 249 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::staggered()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–249

```
249 Возвращает true
```

<a id="sym-1872252"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::order

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 250 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::order()
```

AST · строки 250–250

```
250 Возвращает 2
```

<a id="sym-1872253"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 256 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872299)

Комментарий исходника

```
@brief Triquadratically reconstruct @a inTree at @a inCoord
and store the result in @a result.
@return true if any one of the sampled values is active.
```

<a id="sym-1872254"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 262 · prototype

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872300)

Комментарий исходника

```
@brief Triquadratically reconstruct @a inTree at to @a inCoord.
@return the reconstructed value
```

<a id="sym-1872255"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::GridSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 294 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::GridSampler(const GridType & grid)
```

AST · строки 294–295

```
295 Инициализирует — : mTree(&(grid.tree())), mTransform(&(grid.transform()))
295 Пустое тело функции.
```

<a id="sym-1872256"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::GridSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 299 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::GridSampler(const TreeType & tree,const math::Transform & transform)
```

AST · строки 299–300

```
300 Инициализирует — : mTree(&tree), mTransform(&transform)
300 Пустое тело функции.
```

<a id="sym-1872257"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 302 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::transform() const
```

Границы Ctags · строки 302–302

```
302 Возвращает *mTransform
```

<a id="sym-1872258"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 309 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel(const RealType & x,const RealType & y,const RealType & z) const
```

AST · строки 309–312

```
311 Возвращает this->isSample(Vec3d(x,y,z))
```

<a id="sym-1872259"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 318 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel(typename Coord::ValueType i,typename Coord::ValueType j,typename Coord::ValueType k) const
```

AST · строки 318–323

```
322 Возвращает this->isSample(Coord(i,j,k))
```

<a id="sym-1872260"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 327 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample(const Coord & ijk) const
```

Возвращает результат mTree->getValue с аргументами ijk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает mTree->getValue(ijk)
```

<a id="sym-1872261"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 331 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample(const Vec3d & ispoint) const
```

AST · строки 331–336

```
333 Объявляет — ValueType result = zeroVal<ValueType>();
334 Вызывает SamplerType::sample(*mTree, ispoint, result)
335 Возвращает result
```

<a id="sym-1872262"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::wsSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 340 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::wsSample(const Vec3d & wspoint) const
```

AST · строки 340–345

```
342 Объявляет — ValueType result = zeroVal<ValueType>();
343 Вызывает SamplerType::sample(*mTree, mTransform->worldToIndex(wspoint), result)
344 Возвращает result
```

<a id="sym-1872263"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::GridSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 377 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::GridSampler(const AccessorType & acc,const math::Transform & transform)
```

AST · строки 377–379

```
379 Инициализирует — : mAccessor(&acc), mTransform(&transform)
379 Пустое тело функции.
```

<a id="sym-1872264"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 381 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::transform() const
```

Границы Ctags · строки 381–381

```
381 Возвращает *mTransform
```

<a id="sym-1872265"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 388 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel(const RealType & x,const RealType & y,const RealType & z) const
```

AST · строки 388–391

```
390 Возвращает this->isSample(Vec3d(x,y,z))
```

<a id="sym-1872266"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 397 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::sampleVoxel(typename Coord::ValueType i,typename Coord::ValueType j,typename Coord::ValueType k) const
```

AST · строки 397–402

```
401 Возвращает this->isSample(Coord(i,j,k))
```

<a id="sym-1872267"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 406 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample(const Coord & ijk) const
```

Возвращает результат mAccessor->getValue с аргументами ijk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает mAccessor->getValue(ijk)
```

<a id="sym-1872268"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 410 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::isSample(const Vec3d & ispoint) const
```

AST · строки 410–415

```
412 Объявляет — ValueType result = zeroVal<ValueType>();
413 Вызывает SamplerType::sample(*mAccessor, ispoint, result)
414 Возвращает result
```

<a id="sym-1872269"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::wsSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 419 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::GridSampler::wsSample(const Vec3d & wspoint) const
```

AST · строки 419–424

```
421 Объявляет — ValueType result = zeroVal<ValueType>();
422 Вызывает SamplerType::sample(*mAccessor, mTransform->worldToIndex(wspoint), result)
423 Возвращает result
```

<a id="sym-1872270"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::DualGridSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 457 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::DualGridSampler(const GridType & sourceGrid,const math::Transform & targetXform)
```

AST · строки 457–464

```
459 Инициализирует — : mSourceTree(&(sourceGrid.tree())) , mSourceXform(&(sourceGrid.transform())) , mTargetXform(&targetXform) , mAligned(targetXform == *mSourceXform)
463 Пустое тело функции.
```

<a id="sym-1872271"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::DualGridSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 469 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::DualGridSampler(const TreeType & sourceTree,const math::Transform & sourceXform,const math::Transform & targetXform)
```

AST · строки 469–477

```
472 Инициализирует — : mSourceTree(&sourceTree) , mSourceXform(&sourceXform) , mTargetXform(&targetXform) , mAligned(targetXform == sourceXform)
476 Пустое тело функции.
```

<a id="sym-1872272"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 480 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::operator ()(const Coord & ijk) const
```

AST · строки 480–485

```
482 Если (mAligned)
482   Возвращает mSourceTree->getValue(ijk)
483 Объявляет — const Vec3R world = mTargetXform->indexToWorld(ijk);
484 Возвращает SamplerT::sample(*mSourceTree, mSourceXform->worldToIndex(world))
```

<a id="sym-1872273"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::isAligned

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 487 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::isAligned() const
```

AST · строки 487–487

```
487 Возвращает mAligned
```

<a id="sym-1872274"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::DualGridSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 510 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::DualGridSampler(const AccessorType & sourceAccessor,const math::Transform & sourceXform,const math::Transform & targetXform)
```

AST · строки 510–518

```
513 Инициализирует — : mSourceAcc(&sourceAccessor) , mSourceXform(&sourceXform) , mTargetXform(&targetXform) , mAligned(targetXform == sourceXform)
517 Пустое тело функции.
```

<a id="sym-1872275"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 521 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::operator ()(const Coord & ijk) const
```

AST · строки 521–526

```
523 Если (mAligned)
523   Возвращает mSourceAcc->getValue(ijk)
524 Объявляет — const Vec3R world = mTargetXform->indexToWorld(ijk);
525 Возвращает SamplerT::sample(*mSourceAcc, mSourceXform->worldToIndex(world))
```

<a id="sym-1872276"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::isAligned

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 528 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::DualGridSampler::isAligned() const
```

AST · строки 528–528

```
528 Возвращает mAligned
```

<a id="sym-1872277"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::AlphaMask::AlphaMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 554 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::AlphaMask::AlphaMask(const GridT & grid,const MaskT & mask,FloatT min,FloatT max,bool invert)
```

AST · строки 554–562

```
555 Инициализирует — : mAcc(mask.tree()) , mSampler(mAcc, mask.transform() , grid.transform()) , mMin(min) , mInvNorm(1/(max-min)) , mInvert(invert)
561 Вызывает OPENVDB_ASSERT(min < max)
```

<a id="sym-1872278"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::AlphaMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 564 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::AlphaMask::operator ()(const Coord & xyz,FloatT & a,FloatT & b) const
```

AST · строки 564–570

```
566 Записывает в a значение math::SmoothUnitStep( (mSampler(xyz) - mMin) * mInvNorm )
567 Записывает в b значение 1 - a
568 Если (mInvert)
568   Вызывает std::swap(a,b)
569 Возвращает a>0
```

<a id="sym-1872279"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::local_util::floorVec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 585 · function

```
Vec3i openvdb::OPENVDB_VERSION_NAME::tools::local_util::floorVec3(const Vec3R & v)
```

AST · строки 585–588

```
587 Возвращает Vec3i(int(std::floor(v(0))), int(std::floor(v(1))), int(std::floor(v(2))))
```

<a id="sym-1872280"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::local_util::ceilVec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 592 · function

```
Vec3i openvdb::OPENVDB_VERSION_NAME::tools::local_util::ceilVec3(const Vec3R & v)
```

AST · строки 592–595

```
594 Возвращает Vec3i(int(std::ceil(v(0))), int(std::ceil(v(1))), int(std::ceil(v(2))))
```

<a id="sym-1872281"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::local_util::roundVec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 599 · function

```
Vec3i openvdb::OPENVDB_VERSION_NAME::tools::local_util::roundVec3(const Vec3R & v)
```

AST · строки 599–602

```
601 Возвращает Vec3i(int(::round(v(0))), int(::round(v(1))), int(::round(v(2))))
```

<a id="sym-1872282"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 612 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

AST · строки 612–616

```
615 Возвращает inTree.probeValue(Coord(local_util::roundVec3(inCoord)), result)
```

<a id="sym-1872283"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 620 · function

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::PointSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

AST · строки 620–623

```
622 Возвращает inTree.getValue(Coord(local_util::roundVec3(inCoord)))
```

<a id="sym-1872284"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::getValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 630 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::getValues(ValueT (& data)[N][N][N],const TreeT & inTree,Coord ijk)
```

AST · строки 630–655

```
632 Записывает в data[0][0][0] значение inTree.getValue(ijk)
634 Обновляет ijk[2] операцией += с 1
635 Записывает в data[0][0][1] значение inTree.getValue(ijk)
637 Обновляет ijk[1] операцией += с 1
638 Записывает в data[0][1][1] значение inTree.getValue(ijk)
640 Обновляет ijk[2] операцией -= с 1
641 Записывает в data[0][1][0] значение inTree.getValue(ijk)
643 Обновляет ijk[0] операцией += с 1
644 Обновляет ijk[1] операцией -= с 1
645 Записывает в data[1][0][0] значение inTree.getValue(ijk)
647 Обновляет ijk[2] операцией += с 1
648 Записывает в data[1][0][1] значение inTree.getValue(ijk)
650 Обновляет ijk[1] операцией += с 1
651 Записывает в data[1][1][1] значение inTree.getValue(ijk)
653 Обновляет ijk[2] операцией -= с 1
654 Записывает в data[1][1][0] значение inTree.getValue(ijk)
```

<a id="sym-1872285"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::probeValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 659 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::probeValues(ValueT (& data)[N][N][N],const TreeT & inTree,Coord ijk)
```

AST · строки 659–687

```
661 Объявляет — bool hasActiveValues = false;
662 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[0][0][0])
664 Обновляет ijk[2] операцией += с 1
665 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[0][0][1])
667 Обновляет ijk[1] операцией += с 1
668 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[0][1][1])
670 Обновляет ijk[2] операцией -= с 1
671 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[0][1][0])
673 Обновляет ijk[0] операцией += с 1
674 Обновляет ijk[1] операцией -= с 1
675 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[1][0][0])
677 Обновляет ijk[2] операцией += с 1
678 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[1][0][1])
680 Обновляет ijk[1] операцией += с 1
681 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[1][1][1])
683 Обновляет ijk[2] операцией -= с 1
684 Обновляет hasActiveValues операцией |= с inTree.probeValue(ijk, data[1][1][0])
686 Возвращает hasActiveValues
```

<a id="sym-1872286"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::extrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 691 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::extrema(ValueT (& data)[N][N][N],ValueT & vMin,ValueT & vMax)
```

AST · строки 691–708

```
693 Записывает в vMin значение vMax = data[0][0][0]
694 Записывает в vMin значение math::Min(vMin, data[0][0][1])
695 Записывает в vMax значение math::Max(vMax, data[0][0][1])
696 Записывает в vMin значение math::Min(vMin, data[0][1][0])
697 Записывает в vMax значение math::Max(vMax, data[0][1][0])
698 Записывает в vMin значение math::Min(vMin, data[0][1][1])
699 Записывает в vMax значение math::Max(vMax, data[0][1][1])
700 Записывает в vMin значение math::Min(vMin, data[1][0][0])
701 Записывает в vMax значение math::Max(vMax, data[1][0][0])
702 Записывает в vMin значение math::Min(vMin, data[1][0][1])
703 Записывает в vMax значение math::Max(vMax, data[1][0][1])
704 Записывает в vMin значение math::Min(vMin, data[1][1][0])
705 Записывает в vMax значение math::Max(vMax, data[1][1][0])
706 Записывает в vMin значение math::Min(vMin, data[1][1][1])
707 Записывает в vMax значение math::Max(vMax, data[1][1][1])
```

<a id="sym-1872287"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::trilinearInterpolation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 713 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::trilinearInterpolation(ValueT (& data)[N][N][N],const Vec3R & uvw)
```

AST с фрагментами · строки 713–739

```
715 Объявляет — auto _interpolate = [](const ValueT& a, const ValueT& b, double weight) { OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto temp = (b - a) * weight; OPENVDB_NO_TYPE_CONVERSION_WARNING_END return static_cast<ValueT>(a + ValueT(temp)); };
729 Возвращает _interpolate( _interpolate( _interpolate(data[0][0][0], data[0][0][1], uvw[2]), _interpolate(data[0][1][0], data[0][1][1], uvw[2]), uvw[1]), _interpolate( _interpolate(data[1][0][0], data[1][0][1], uvw[2]), _interpolate(data[1][1][0], data[1][1][1], uvw[2]), uvw[1]), uvw[0])
```

<a id="sym-1872288"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::trilinearInterpolation::__anon66f646b00102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 716 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::trilinearInterpolation::__anon66f646b00102(const ValueT& a, const ValueT& b, double weight)
```

Лямбда AST с фрагментами · строки 716–721

```
715 Захват лямбды — []
717 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto temp = (b - a) * weight;
719 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return static_cast<ValueT>(a + ValueT(temp));
```

<a id="sym-1872289"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 744 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

AST · строки 744–761

```
747 Операция — using ValueT = typename TreeT::ValueType;
749 Объявляет — const Vec3i inIdx = local_util::floorVec3(inCoord);
750 Объявляет — const Vec3R uvw = inCoord - inIdx;
754 Объявляет — ValueT data[2][2][2];
756 Объявляет — const bool hasActiveValues = BoxSampler::probeValues(data, inTree, Coord(inIdx));
758 Записывает в result значение BoxSampler::trilinearInterpolation(data, uvw)
760 Возвращает hasActiveValues
```

<a id="sym-1872290"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 766 · function

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::BoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

AST · строки 766–780

```
768 Операция — using ValueT = typename TreeT::ValueType;
770 Объявляет — const Vec3i inIdx = local_util::floorVec3(inCoord);
771 Объявляет — const Vec3R uvw = inCoord - inIdx;
775 Объявляет — ValueT data[2][2][2];
777 Вызывает BoxSampler::getValues(data, inTree, Coord(inIdx))
779 Возвращает BoxSampler::trilinearInterpolation(data, uvw)
```

<a id="sym-1872291"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::triquadraticInterpolation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 787 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::triquadraticInterpolation(ValueT (& data)[N][N][N],const Vec3R & uvw)
```

AST с фрагментами · строки 787–827

```
789 Объявляет — auto _interpolate = [](const ValueT* value, double weight) { OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const ValueT a = static_cast<ValueT>(0.5 * (value[0] + value[2]) - value[1]), b = static_cast<ValueT>(0.5 * (value[2] - value[0])), c = static_cast<ValueT>(value[1]); const auto temp = weight * (weight * a + b) + c; OPENVDB_NO_TYPE_CONVERSION_WARNING_END return static_cast<ValueT>(temp); };
802 Объявляет — ValueT vx[3];
803 Цикл — for (int dx = 0; dx < 3; ++dx)
804   Объявляет — ValueT vy[3];
805   Цикл — for (int dy = 0; dy < 3; ++dy)
816     Объявляет — const ValueT* vz = &data[dx][dy][0];
817     Записывает в vy[dy] значение _interpolate(vz, uvw.z())
822   Записывает в vx[dx] значение _interpolate(vy, uvw.y())
826 Возвращает _interpolate(vx, uvw.x())
```

<a id="sym-1872292"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::triquadraticInterpolation::__anon66f646b00202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 790 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::triquadraticInterpolation::__anon66f646b00202(const ValueT* value, double weight)
```

Лямбда AST с фрагментами · строки 790–799

```
789 Захват лямбды — []
791 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const ValueT a = static_cast<ValueT>(0.5 * (value[0] + value[2]) - value[1]), b = static_cast<ValueT>(0.5 * (value[2] - value[0])), c = static_cast<ValueT>(value[1]);
796 Объявляет — const auto temp = weight * (weight * a + b) + c;
797 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return static_cast<ValueT>(temp);
```

<a id="sym-1872293"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 831 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

AST · строки 831–854

```
834 Операция — using ValueT = typename TreeT::ValueType;
836 Объявляет — const Vec3i inIdx = local_util::floorVec3(inCoord), inLoIdx = inIdx - Vec3i(1, 1, 1);
837 Объявляет — const Vec3R uvw = inCoord - inIdx;
841 Объявляет — bool active = false;
842 Объявляет — ValueT data[3][3][3];
843 Цикл — for (int dx = 0, ix = inLoIdx.x(); dx < 3; ++dx, ++ix)
844   Цикл — for (int dy = 0, iy = inLoIdx.y(); dy < 3; ++dy, ++iy)
845     Цикл — for (int dz = 0, iz = inLoIdx.z(); dz < 3; ++dz, ++iz)
846       Если (inTree.probeValue(Coord(ix, iy, iz), data[dx][dy][dz]))
846         Записывает в active значение true
851 Записывает в result значение QuadraticSampler::triquadraticInterpolation(data, uvw)
853 Возвращает active
```

<a id="sym-1872294"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 858 · function

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::QuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

AST · строки 858–877

```
860 Операция — using ValueT = typename TreeT::ValueType;
862 Объявляет — const Vec3i inIdx = local_util::floorVec3(inCoord), inLoIdx = inIdx - Vec3i(1, 1, 1);
863 Объявляет — const Vec3R uvw = inCoord - inIdx;
867 Объявляет — ValueT data[3][3][3];
868 Цикл — for (int dx = 0, ix = inLoIdx.x(); dx < 3; ++dx, ++ix)
869   Цикл — for (int dy = 0, iy = inLoIdx.y(); dy < 3; ++dy, ++iy)
870     Цикл — for (int dz = 0, iz = inLoIdx.z(); dz < 3; ++dz, ++iz)
871       Записывает в data[dx][dy][dz] значение inTree.getValue(Coord(ix, iy, iz))
876 Возвращает QuadraticSampler::triquadraticInterpolation(data, uvw)
```

<a id="sym-1872295"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 885 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

AST · строки 885–902

```
888 Операция — using ValueType = typename TreeT::ValueType;
890 Объявляет — ValueType tempX, tempY, tempZ;
891 Объявляет — bool active = false;
893 Записывает в active значение PointSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.5, 0, 0), tempX) || active
894 Записывает в active значение PointSampler::sample<TreeT>(inTree, inCoord + Vec3R(0, 0.5, 0), tempY) || active
895 Записывает в active значение PointSampler::sample<TreeT>(inTree, inCoord + Vec3R(0, 0, 0.5), tempZ) || active
897 Записывает в result.x() значение tempX.x()
898 Записывает в result.y() значение tempY.y()
899 Записывает в result.z() значение tempZ.z()
901 Возвращает active
```

<a id="sym-1872296"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 906 · function

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::StaggeredPointSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

AST · строки 906–915

```
908 Операция — using ValueT = typename TreeT::ValueType;
910 Объявляет — const ValueT tempX = PointSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.5, 0.0, 0.0));
911 Объявляет — const ValueT tempY = PointSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.0, 0.5, 0.0));
912 Объявляет — const ValueT tempZ = PointSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.0, 0.0, 0.5));
914 Возвращает ValueT(tempX.x(), tempY.y(), tempZ.z())
```

<a id="sym-1872297"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 923 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

AST · строки 923–941

```
926 Операция — using ValueType = typename TreeT::ValueType;
928 Объявляет — ValueType tempX, tempY, tempZ;
929 Записывает в tempX значение tempY = tempZ = zeroVal<ValueType>()
930 Объявляет — bool active = false;
932 Записывает в active значение BoxSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.5, 0, 0), tempX) || active
933 Записывает в active значение BoxSampler::sample<TreeT>(inTree, inCoord + Vec3R(0, 0.5, 0), tempY) || active
934 Записывает в active значение BoxSampler::sample<TreeT>(inTree, inCoord + Vec3R(0, 0, 0.5), tempZ) || active
936 Записывает в result.x() значение tempX.x()
937 Записывает в result.y() значение tempY.y()
938 Записывает в result.z() значение tempZ.z()
940 Возвращает active
```

<a id="sym-1872298"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 945 · function

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::StaggeredBoxSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

AST · строки 945–954

```
947 Операция — using ValueT = typename TreeT::ValueType;
949 Объявляет — const ValueT tempX = BoxSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.5, 0.0, 0.0));
950 Объявляет — const ValueT tempY = BoxSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.0, 0.5, 0.0));
951 Объявляет — const ValueT tempZ = BoxSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.0, 0.0, 0.5));
953 Возвращает ValueT(tempX.x(), tempY.y(), tempZ.z())
```

<a id="sym-1872299"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 962 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

AST · строки 962–979

```
965 Операция — using ValueType = typename TreeT::ValueType;
967 Объявляет — ValueType tempX, tempY, tempZ;
968 Объявляет — bool active = false;
970 Записывает в active значение QuadraticSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.5, 0, 0), tempX) || active
971 Записывает в active значение QuadraticSampler::sample<TreeT>(inTree, inCoord + Vec3R(0, 0.5, 0), tempY) || active
972 Записывает в active значение QuadraticSampler::sample<TreeT>(inTree, inCoord + Vec3R(0, 0, 0.5), tempZ) || active
974 Записывает в result.x() значение tempX.x()
975 Записывает в result.y() значение tempY.y()
976 Записывает в result.z() значение tempZ.z()
978 Возвращает active
```

<a id="sym-1872300"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Interpolation.h, строка 983 · function

```
TreeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::StaggeredQuadraticSampler::sample(const TreeT & inTree,const Vec3R & inCoord)
```

AST · строки 983–992

```
985 Операция — using ValueT = typename TreeT::ValueType;
987 Объявляет — const ValueT tempX = QuadraticSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.5, 0.0, 0.0));
988 Объявляет — const ValueT tempY = QuadraticSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.0, 0.5, 0.0));
989 Объявляет — const ValueT tempZ = QuadraticSampler::sample<TreeT>(inTree, inCoord + Vec3R(0.0, 0.0, 0.5));
991 Возвращает ValueT(tempX.x(), tempY.y(), tempZ.z())
```

<a id="sym-1872301"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::LevelSetAdvection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 86 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::LevelSetAdvection(GridT & grid,const FieldT & field,InterruptT * interrupt=nullptr)
```

AST · строки 86–89

```
86 Инициализирует — : mTracker(grid, interrupt), mField(field), mSpatialScheme(math::HJWENO5_BIAS), mTemporalScheme(math::TVD_RK2)
89 Пустое тело функции.
```

<a id="sym-1872302"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::~LevelSetAdvection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 91 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::~LevelSetAdvection()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1872303"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 94 · function

```
math::BiasedGradientScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getSpatialScheme() const
```

AST · строки 94–94

```
94 Возвращает mSpatialScheme
```

<a id="sym-1872304"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 96 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setSpatialScheme(math::BiasedGradientScheme scheme)
```

Выполняет присваивание mSpatialScheme из scheme. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в mSpatialScheme значение scheme
```

<a id="sym-1872305"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 99 · function

```
math::TemporalIntegrationScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getTemporalScheme() const
```

AST · строки 99–99

```
99 Возвращает mTemporalScheme
```

<a id="sym-1872306"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 101 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setTemporalScheme(math::TemporalIntegrationScheme scheme)
```

Выполняет присваивание mTemporalScheme из scheme. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в mTemporalScheme значение scheme
```

<a id="sym-1872307"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getTrackerSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 104 · function

```
math::BiasedGradientScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getTrackerSpatialScheme() const
```

Возвращает результат mTracker.getSpatialScheme без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–106

```
105 Возвращает mTracker.getSpatialScheme()
```

<a id="sym-1872308"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setTrackerSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 108 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setTrackerSpatialScheme(math::BiasedGradientScheme scheme)
```

Передаёт управление mTracker.setSpatialScheme с аргументами scheme. Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает mTracker.setSpatialScheme(scheme)
```

<a id="sym-1872309"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getTrackerTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 112 · function

```
math::TemporalIntegrationScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getTrackerTemporalScheme() const
```

Возвращает результат mTracker.getTemporalScheme без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–114

```
113 Возвращает mTracker.getTemporalScheme()
```

<a id="sym-1872310"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setTrackerTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 116 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setTrackerTemporalScheme(math::TemporalIntegrationScheme scheme)
```

Передаёт управление mTracker.setTemporalScheme с аргументами scheme. Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает mTracker.setTemporalScheme(scheme)
```

<a id="sym-1872311"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getNormCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 122 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getNormCount() const
```

Возвращает результат mTracker.getNormCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает mTracker.getNormCount()
```

<a id="sym-1872312"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setNormCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 125 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setNormCount(int n)
```

Передаёт управление mTracker.setNormCount с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 125–125

```
125 Вызывает mTracker.setNormCount(n)
```

<a id="sym-1872313"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 128 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::getGrainSize() const
```

Возвращает результат mTracker.getGrainSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает mTracker.getGrainSize()
```

<a id="sym-1872314"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 131 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::setGrainSize(int grainsize)
```

Передаёт управление mTracker.setGrainSize с аргументами grainsize. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает mTracker.setGrainSize(grainsize)
```

<a id="sym-1872315"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 137 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872337)

Комментарий исходника

```
Advect the level set from its current time, time0, to its
final time, time1. If time0>time1 backward advection is performed.

@return number of CFL iterations used to advect from time0 to time1
```

<a id="sym-1872316"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::LevelSetAdvection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 141 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::LevelSetAdvection(const LevelSetAdvection &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1872317"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 142 · prototype

```
LevelSetAdvection & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::operator =(const LevelSetAdvection &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872318"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 150 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect(LevelSetAdvection & parent)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872341)

Комментарий исходника

```
Main constructor
```

<a id="sym-1872319"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 152 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect(const Advect & other)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872342)

Комментарий исходника

```
Shallow copy constructor called by tbb::parallel_for() threads
```

<a id="sym-1872320"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::~Advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 154 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::~Advect()
```

AST · строки 154–154

```
154 Если (mIsMaster)
154   Вызывает this->clearField()
```

<a id="sym-1872321"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 157 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::advect(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872343)

Комментарий исходника

```
Advect the level set from its current time, time0, to its final time, time1.
@return number of CFL iterations
```

<a id="sym-1872322"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 159 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::operator ()(const LeafRange & r) const
```

AST · строки 159–163

```
161 Если (mTask)
161   Вызывает mTask(const_cast<Advect*>(this), r)
162 Иначе
162   Вызывает OPENVDB_THROW(ValueError, "task is undefined - don\'t call this method directly")
```

<a id="sym-1872323"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 165 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::cook(const char * msg,size_t swapBuffer=0)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872347)

Комментарий исходника

```
method calling tbb
```

<a id="sym-1872324"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 167 · prototype

```
GridT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleField(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872344)

Комментарий исходника

```
Sample field and return the CFL time step
```

<a id="sym-1872325"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 168 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sample(const LeafRange & r,ValueType t0,ValueType t1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872345)

<a id="sym-1872326"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleXformed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 169 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleXformed(const LeafRange & r,ValueType t0,ValueType t1)
```

AST · строки 169–172

```
171 Операция — this->sample<false>(r, t0, t1)
```

<a id="sym-1872327"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleAligned

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 173 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleAligned(const LeafRange & r,ValueType t0,ValueType t1)
```

AST · строки 173–176

```
175 Операция — this->sample<true>(r, t0, t1)
```

<a id="sym-1872328"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::clearField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 177 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::clearField()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872346)

<a id="sym-1872329"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 181 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler(const LeafRange &,ValueType,Index,Index)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872348)

Комментарий исходника

```
Convex combination of Phi and a forward Euler advection steps:
Phi(result) = alpha * Phi(phi) + (1-alpha) * (Phi(0) - dt * Speed(speed)*|Grad[Phi(0)]|);
```

<a id="sym-1872330"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 182 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler01(const LeafRange & r,ValueType t)
```

AST · строки 182–182

```
182 Вызывает this->euler<0,1>(r, t, 0, 1)
```

<a id="sym-1872331"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler12

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 183 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler12(const LeafRange & r,ValueType t)
```

AST · строки 183–183

```
183 Вызывает this->euler<1,2>(r, t, 1, 1)
```

<a id="sym-1872332"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler34

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 184 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler34(const LeafRange & r,ValueType t)
```

AST · строки 184–184

```
184 Вызывает this->euler<3,4>(r, t, 1, 2)
```

<a id="sym-1872333"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler13

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 185 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler13(const LeafRange & r,ValueType t)
```

AST · строки 185–185

```
185 Вызывает this->euler<1,3>(r, t, 1, 2)
```

<a id="sym-1872334"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 196 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect1(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872338)

<a id="sym-1872335"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 200 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect2(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872339)

<a id="sym-1872336"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 205 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect3(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872340)

<a id="sym-1872337"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 218 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect(ValueType time0,ValueType time1)
```

AST · строки 218–235

```
220 Выбор ветви — switch (mSpatialScheme)
221   Ветка math::FIRST_BIAS
222     Возвращает this->advect1<math::FIRST_BIAS >(time0, time1)
223   Ветка math::SECOND_BIAS
224     Возвращает this->advect1<math::SECOND_BIAS >(time0, time1)
225   Ветка math::THIRD_BIAS
226     Возвращает this->advect1<math::THIRD_BIAS >(time0, time1)
227   Ветка math::WENO5_BIAS
228     Возвращает this->advect1<math::WENO5_BIAS >(time0, time1)
229   Ветка math::HJWENO5_BIAS
230     Возвращает this->advect1<math::HJWENO5_BIAS>(time0, time1)
231   Ветка default
232     Вызывает OPENVDB_THROW(ValueError, "Spatial difference scheme not supported!")
234 Возвращает 0
```

<a id="sym-1872338"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 241 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect1(ValueType time0,ValueType time1)
```

AST · строки 241–254

```
243 Выбор ветви — switch (mTemporalScheme)
244   Ветка math::TVD_RK1
245     Возвращает this->advect2<SpatialScheme, math::TVD_RK1>(time0, time1)
246   Ветка math::TVD_RK2
247     Возвращает this->advect2<SpatialScheme, math::TVD_RK2>(time0, time1)
248   Ветка math::TVD_RK3
249     Возвращает this->advect2<SpatialScheme, math::TVD_RK3>(time0, time1)
250   Ветка default
251     Вызывает OPENVDB_THROW(ValueError, "Temporal integration scheme not supported!")
253 Возвращает 0
```

<a id="sym-1872339"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 260 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect2(ValueType time0,ValueType time1)
```

AST · строки 260–276

```
262 Объявляет — const math::Transform& trans = mTracker.grid().transform();
263 Если (trans.mapType() == math::UniformScaleMap::mapType())
264   Возвращает this->advect3<SpatialScheme, TemporalScheme, math::UniformScaleMap>(time0, time1)
265 Иначе
265   Если (trans.mapType() == math::UniformScaleTranslateMap::mapType())
266     Возвращает this->advect3<SpatialScheme, TemporalScheme, math::UniformScaleTranslateMap>( time0, time1)
268   Иначе
268     Если (trans.mapType() == math::UnitaryMap::mapType())
269       Возвращает this->advect3<SpatialScheme, TemporalScheme, math::UnitaryMap >(time0, time1)
270     Иначе
270       Если (trans.mapType() == math::TranslationMap::mapType())
271         Возвращает this->advect3<SpatialScheme, TemporalScheme, math::TranslationMap>(time0, time1)
272       Иначе
273         Вызывает OPENVDB_THROW(ValueError, "MapType not supported!")
275 Возвращает 0
```

<a id="sym-1872340"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 285 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::advect3(ValueType time0,ValueType time1)
```

AST · строки 285–289

```
287 Объявляет — Advect<MapT, SpatialScheme, TemporalScheme> tmp(*this);
288 Возвращает tmp.advect(time0, time1)
```

<a id="sym-1872341"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 303 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect(LevelSetAdvection & parent)
```

AST · строки 303–311

```
304 Инициализирует — : mParent(parent) , mVelocity(nullptr) , mOffsets(nullptr) , mMap(parent.mTracker.grid().transform().template constMap<MapT>().get()) , mTask(0) , mIsMaster(true)
310 Пустое тело функции.
```

<a id="sym-1872342"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 322 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::Advect(const Advect & other)
```

AST · строки 322–330

```
323 Инициализирует — : mParent(other.mParent) , mVelocity(other.mVelocity) , mOffsets(other.mOffsets) , mMap(other.mMap) , mTask(other.mTask) , mIsMaster(false)
329 Пустое тело функции.
```

<a id="sym-1872343"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 341 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::advect(ValueType time0,ValueType time1)
```

AST с фрагментами · строки 341–418

```
343 Операция — namespace ph = std::placeholders;
346 Объявляет — size_t countCFL = 0;
347 Если ( math::isZero(time0 - time1) )
347   Возвращает countCFL
348 Объявляет — const bool isForward = time0 < time1;
349 Цикл с условием — while ((isForward ? time0<time1 : time0>time1) && mParent.mTracker.checkInterrupter())
352   Вызывает mParent.mTracker.leafs().rebuildAuxBuffers(TemporalScheme == math::TVD_RK3 ? 2 : 1)
355   Объявляет — const ValueType dt = this->sampleField(time0, time1);
356   Если ( math::isZero(dt) )
356     Выходит из ближайшего цикла или switch — break;
358   Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN //switch is resolved at compile-time
408   Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END time0 += isForward ? dt : -dt;
411   Операция — ++countCFL
412   Вызывает mParent.mTracker.leafs().removeAuxBuffers()
413   Вызывает this->clearField()
415   Вызывает mParent.mTracker.track()
417 Возвращает countCFL
```

<a id="sym-1872344"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 429 · function

```
GridT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sampleField(ValueType time0,ValueType time1)
```

AST · строки 429–464

```
431 Операция — namespace ph = std::placeholders;
433 Объявляет — const int grainSize = mParent.mTracker.getGrainSize();
434 Объявляет — const size_t leafCount = mParent.mTracker.leafs().leafCount();
435 Если (leafCount==0)
435   Возвращает ValueType(0.0)
438 Объявляет — size_t size=0, voxelCount=mParent.mTracker.leafs().getPrefixSum(mOffsets, size, grainSize);
441 Если (mParent.mField.transform() == mParent.mTracker.grid().transform())
442   Записывает в mTask значение std::bind(&Advect::sampleAligned, ph::_1, ph::_2, time0, time1)
443 Иначе
444   Записывает в mTask значение std::bind(&Advect::sampleXformed, ph::_1, ph::_2, time0, time1)
446 Вызывает OPENVDB_ASSERT(voxelCount == mParent.mTracker.grid().activeVoxelCount())
447 Записывает в mVelocity значение new VectorType[ voxelCount ]
448 Вызывает this->cook("Sampling advection field")
451 Объявляет — ValueType maxAbsV = 0;
452 Объявляет — VectorType* v = mVelocity;
453 Цикл — for (size_t i = 0; i < voxelCount; ++i, ++v)
454   Записывает в maxAbsV значение math::Max(maxAbsV, ValueType(v->lengthSqr()))
458 Если (math::isApproxZero(maxAbsV, math::Delta<ValueType>::value()))
458   Возвращает ValueType(0)
459 Объявляет — static const ValueType CFL = (TemporalScheme == math::TVD_RK1 ? ValueType(0.3) : TemporalScheme == math::TVD_RK2 ? ValueType(0.9) : ValueType(1.0))/math::Sqrt(ValueType(3.0));
462 Объявляет — const ValueType dt = math::Abs(time1 - time0), dx = mParent.mTracker.voxelSize();
463 Возвращает math::Min(dt, ValueType(CFL*dx/math::Sqrt(maxAbsV)))
```

<a id="sym-1872345"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 476 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::sample(const LeafRange & range,ValueType time0,ValueType time1)
```

AST с фрагментами · строки 476–493

```
478 Объявляет — const bool isForward = time0 < time1;
479 Операция — using VoxelIterT = typename LeafType::ValueOnCIter;
480 Объявляет — const MapT& map = *mMap;
481 Объявляет — const FieldT field( mParent.mField );
482 Вызывает mParent.mTracker.checkInterrupter()
483 Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
484   Объявляет — VectorType* vel = mVelocity + mOffsets[ leafIter.pos() ];
485   Цикл — for (VoxelIterT iter = leafIter->cbeginValueOn(); iter; ++iter, ++vel)
486     Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const VectorType v = Aligned ? field(iter.getCoord(), time0) ://resolved at compile time field(map.applyMap(iter.getCoord().asVec3d()), time0);
489     Записывает в *vel значение isForward ? v : -v
490     Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
```

<a id="sym-1872346"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::clearField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 504 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::clearField()
```

AST · строки 504–510

```
506 Операция — delete [] mOffsets
507 Операция — delete [] mVelocity
508 Записывает в mOffsets значение nullptr
509 Записывает в mVelocity значение nullptr
```

<a id="sym-1872347"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 521 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::cook(const char * msg,size_t swapBuffer)
```

AST · строки 521–533

```
523 Вызывает mParent.mTracker.startInterrupter( msg )
525 Объявляет — const int grainSize = mParent.mTracker.getGrainSize();
526 Объявляет — const LeafRange range = mParent.mTracker.leafs().leafRange(grainSize);
528 Операция — grainSize == 0 ? (*this)(range) : tbb::parallel_for(range, *this)
530 Вызывает mParent.mTracker.leafs().swapLeafBuffer(swapBuffer, grainSize == 0)
532 Вызывает mParent.mTracker.endInterrupter()
```

<a id="sym-1872348"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetAdvect.h, строка 547 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetAdvection::Advect::euler(const LeafRange & range,ValueType dt,Index phiBuffer,Index resultBuffer)
```

AST · строки 547–572

```
549 Операция — using SchemeT = math::BIAS_SCHEME<SpatialScheme>;
550 Операция — using StencilT = typename SchemeT::template ISStencil<GridType>::StencilType;
551 Операция — using VoxelIterT = typename LeafType::ValueOnCIter;
552 Операция — using GradT = math::GradientBiased<MapT, SpatialScheme>;
554 Объявляет — static const ValueType Alpha = ValueType(Nominator)/ValueType(Denominator);
555 Объявляет — static const ValueType Beta = ValueType(1) - Alpha;
557 Вызывает mParent.mTracker.checkInterrupter()
558 Объявляет — const MapT& map = *mMap;
559 Объявляет — StencilT stencil(mParent.mTracker.grid());
560 Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
561   Объявляет — const VectorType* vel = mVelocity + mOffsets[ leafIter.pos() ];
562   Объявляет — const ValueType* phi = leafIter.buffer(phiBuffer).data();
563   Объявляет — ValueType* result = leafIter.buffer(resultBuffer).data();
564   Цикл — for (VoxelIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter, ++vel)
565     Объявляет — const Index i = voxelIter.pos();
566     Вызывает stencil.moveTo(voxelIter)
567     Объявляет — const ValueType a = stencil.getValue() - dt * vel->dot(GradT::result(map, stencil, *vel));
569     Записывает в result[i] значение Nominator ? Alpha * phi[i] + Beta * a : a
```

<a id="sym-1872349"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetDilatedMesh.h, строка 48 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec3I> & triangles,ScalarType radius,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874481)

<a id="sym-1872350"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetDilatedMesh.h, строка 71 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec4I> & quads,ScalarType radius,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874482)

<a id="sym-1872351"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetDilatedMesh.h, строка 95 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDilatedMesh(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,ScalarType radius,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874484)

<a id="sym-1872352"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::LevelSetFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 54 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::LevelSetFilter(GridType & grid,InterruptT * interrupt=nullptr)
```

AST · строки 54–60

```
55 Инициализирует — : BaseType(grid, interrupt) , mMinMask(0) , mMaxMask(1) , mInvertMask(false)
59 Пустое тело функции.
```

<a id="sym-1872353"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::~LevelSetFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 62 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::~LevelSetFilter()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1872354"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::minMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 66 · function

```
AlphaType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::minMask() const
```

AST · строки 66–66

```
66 Возвращает mMinMask
```

<a id="sym-1872355"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::maxMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 69 · function

```
AlphaType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::maxMask() const
```

AST · строки 69–69

```
69 Возвращает mMaxMask
```

<a id="sym-1872356"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::setMaskRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::setMaskRange(AlphaType min,AlphaType max)
```

AST · строки 77–82

```
79 Если (!(min < max))
79   Вызывает OPENVDB_THROW(ValueError, "Invalid mask range (expects min < max)")
80 Записывает в mMinMask значение min
81 Записывает в mMaxMask значение max
```

<a id="sym-1872357"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::isMaskInverted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 86 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::isMaskInverted() const
```

AST · строки 86–86

```
86 Возвращает mInvertMask
```

<a id="sym-1872358"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::invertMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 89 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::invertMask(bool invert=true)
```

Выполняет присваивание mInvertMask из invert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в mInvertMask значение invert
```

<a id="sym-1872359"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 93 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::meanCurvature(const MaskType * mask=nullptr)
```

AST · строки 93–96

```
95 Объявляет — Filter f(this, mask);
95 Вызывает f.meanCurvature()
```

<a id="sym-1872360"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::fillet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 110 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::fillet(const MaskType * mask=nullptr)
```

AST · строки 110–113

```
112 Объявляет — Filter f(this, mask);
112 Вызывает f.fillet()
```

<a id="sym-1872361"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 117 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::laplacian(const MaskType * mask=nullptr)
```

AST · строки 117–120

```
119 Объявляет — Filter f(this, mask);
119 Вызывает f.laplacian()
```

<a id="sym-1872362"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::gaussian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 128 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::gaussian(int width=1,const MaskType * mask=nullptr)
```

AST · строки 128–131

```
130 Объявляет — Filter f(this, mask);
130 Вызывает f.gaussian(width)
```

<a id="sym-1872363"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 136 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::offset(ValueType offset,const MaskType * mask=nullptr)
```

AST · строки 136–139

```
138 Объявляет — Filter f(this, mask);
138 Вызывает f.offset(offset)
```

<a id="sym-1872364"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 147 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::median(int width=1,const MaskType * mask=nullptr)
```

AST · строки 147–150

```
149 Объявляет — Filter f(this, mask);
149 Вызывает f.median(width)
```

<a id="sym-1872365"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::mean

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 157 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::mean(int width=1,const MaskType * mask=nullptr)
```

AST · строки 157–160

```
159 Объявляет — Filter f(this, mask);
159 Вызывает f.mean(width)
```

<a id="sym-1872366"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::LevelSetFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 164 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::LevelSetFilter(const LevelSetFilter &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1872367"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 165 · prototype

```
LevelSetFilter & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::operator =(const LevelSetFilter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872368"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 178 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Filter(LevelSetFilter * parent,const MaskType * mask)
```

AST · строки 178–178

```
178 Инициализирует — : mParent(parent), mMask(mask)
178 Пустое тело функции.
```

<a id="sym-1872369"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 179 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Filter(const Filter &)
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872370"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::~Filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 180 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::~Filter()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1872371"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::box

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 182 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::box(int width)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872395)

<a id="sym-1872372"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 183 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::median(int width)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872392)

<a id="sym-1872373"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::mean

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 184 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::mean(int width)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872393)

<a id="sym-1872374"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::gaussian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 185 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::gaussian(int width)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872394)

<a id="sym-1872375"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 186 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacian()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872398)

<a id="sym-1872376"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 187 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvature()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872396)

<a id="sym-1872377"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::fillet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 188 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::fillet()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872397)

<a id="sym-1872378"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 189 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offset(ValueType value)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872399)

<a id="sym-1872379"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 190 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::operator ()(const LeafRange & r) const
```

AST · строки 190–194

```
192 Если (mTask)
192   Вызывает mTask(const_cast<Filter*>(this), r)
193 Иначе
193   Вызывает OPENVDB_THROW(ValueError, "task is undefined - don\'t call this method directly")
```

<a id="sym-1872380"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 195 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::cook(bool swap)
```

AST · строки 195–204

```
197 Объявляет — const int n = mParent->getGrainSize();
198 Если (n>0)
199   Вызывает tbb::parallel_for(mParent->leafs().leafRange(n), *this)
200 Иначе
201   Вызывает (*this)(mParent->leafs().leafRange())
203 Если (swap)
203   Вызывает mParent->leafs().swapLeafBuffer(1, n==0)
```

<a id="sym-1872381"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Avg::Avg

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 208 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Avg::Avg(const GridT & grid,Int32 w)
```

AST · строки 208–209

```
208 Инициализирует — : acc(grid.tree()), width(w), frac(1/ValueType(2*w+1))
209 Пустое тело функции.
```

<a id="sym-1872382"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Avg::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 210 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::Avg::operator ()(Coord xyz)
```

AST · строки 210–216

```
212 Объявляет — ValueType sum = zeroVal<ValueType>();
213 Объявляет — Int32& i = xyz[Axis], j = i + width;
214 Цикл — for (i -= width; i <= j; ++i)
214   Обновляет sum операцией += с acc.getValue(xyz)
215 Возвращает sum*frac
```

<a id="sym-1872383"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 223 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxImpl(const LeafRange & r,Int32 w)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872405)

<a id="sym-1872384"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxXImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 225 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxXImpl(const LeafRange & r,Int32 w)
```

AST · строки 225–225

```
225 Вызывает this->boxImpl<Avg<0> >(r,w)
```

<a id="sym-1872385"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxZImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 226 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxZImpl(const LeafRange & r,Int32 w)
```

AST · строки 226–226

```
226 Вызывает this->boxImpl<Avg<1> >(r,w)
```

<a id="sym-1872386"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxYImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 227 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxYImpl(const LeafRange & r,Int32 w)
```

AST · строки 227–227

```
227 Вызывает this->boxImpl<Avg<2> >(r,w)
```

<a id="sym-1872387"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::medianImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 229 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::medianImpl(const LeafRange &,int)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872404)

<a id="sym-1872388"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvatureImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 230 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvatureImpl(const LeafRange &)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872400)

<a id="sym-1872389"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::filletImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 231 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::filletImpl(const LeafRange &)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872401)

<a id="sym-1872390"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacianImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 232 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacianImpl(const LeafRange &)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872402)

<a id="sym-1872391"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offsetImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 233 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offsetImpl(const LeafRange &,ValueType)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872403)

<a id="sym-1872392"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 250 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::median(int width)
```

Границы Ctags · строки 250–263

```
252 Вызывает mParent->startInterrupter("Median-value flow of level set")
254 Вызывает mParent->leafs().rebuildAuxBuffers(1, mParent->getGrainSize()==0)
256 Записывает в mTask значение std::bind(&Filter::medianImpl, std::placeholders::_1, std::placeholders::_2, std::max(1, width))
258 Вызывает this->cook(true)
260 Вызывает mParent->track()
262 Вызывает mParent->endInterrupter()
```

<a id="sym-1872393"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::mean

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 267 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::mean(int width)
```

Границы Ctags · строки 267–274

```
269 Вызывает mParent->startInterrupter("Mean-value flow of level set")
271 Вызывает this->box(width)
273 Вызывает mParent->endInterrupter()
```

<a id="sym-1872394"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::gaussian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 278 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::gaussian(int width)
```

Границы Ctags · строки 278–285

```
280 Вызывает mParent->startInterrupter("Gaussian flow of level set")
282 Цикл — for (int n=0; n<4; ++n)
282   Вызывает this->box(width)
284 Вызывает mParent->endInterrupter()
```

<a id="sym-1872395"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::box

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 289 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::box(int width)
```

Границы Ctags · строки 289–305

```
291 Вызывает mParent->leafs().rebuildAuxBuffers(1, mParent->getGrainSize()==0)
293 Записывает в width значение std::max(1, width)
295 Записывает в mTask значение std::bind(&Filter::boxXImpl, std::placeholders::_1, std::placeholders::_2, width)
296 Вызывает this->cook(true)
298 Записывает в mTask значение std::bind(&Filter::boxYImpl, std::placeholders::_1, std::placeholders::_2, width)
299 Вызывает this->cook(true)
301 Записывает в mTask значение std::bind(&Filter::boxZImpl, std::placeholders::_1, std::placeholders::_2, width)
302 Вызывает this->cook(true)
304 Вызывает mParent->track()
```

<a id="sym-1872396"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 309 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvature()
```

Границы Ctags · строки 309–321

```
311 Вызывает mParent->startInterrupter("Mean-curvature flow of level set")
313 Вызывает mParent->leafs().rebuildAuxBuffers(1, mParent->getGrainSize()==0)
315 Записывает в mTask значение std::bind(&Filter::meanCurvatureImpl, std::placeholders::_1, std::placeholders::_2)
316 Вызывает this->cook(true)
318 Вызывает mParent->track()
320 Вызывает mParent->endInterrupter()
```

<a id="sym-1872397"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::fillet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 325 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::fillet()
```

Границы Ctags · строки 325–337

```
327 Вызывает mParent->startInterrupter("Filleting level set")
329 Вызывает mParent->leafs().rebuildAuxBuffers(1, mParent->getGrainSize()==0)
331 Записывает в mTask значение std::bind(&Filter::filletImpl, std::placeholders::_1, std::placeholders::_2)
332 Вызывает this->cook(true)
334 Вызывает mParent->track()
336 Вызывает mParent->endInterrupter()
```

<a id="sym-1872398"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 341 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacian()
```

Границы Ctags · строки 341–353

```
343 Вызывает mParent->startInterrupter("Laplacian flow of level set")
345 Вызывает mParent->leafs().rebuildAuxBuffers(1, mParent->getGrainSize()==0)
347 Записывает в mTask значение std::bind(&Filter::laplacianImpl, std::placeholders::_1, std::placeholders::_2)
348 Вызывает this->cook(true)
350 Вызывает mParent->track()
352 Вызывает mParent->endInterrupter()
```

<a id="sym-1872399"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 357 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offset(ValueType value)
```

Границы Ctags · строки 357–377

```
359 Вызывает mParent->startInterrupter("Offsetting level set")
361 Вызывает mParent->leafs().removeAuxBuffers()
363 Объявляет — const ValueType CFL = ValueType(0.5) * mParent->voxelSize(), offset = openvdb::math::Abs(value);
364 Объявляет — ValueType dist = 0.0;
365 Цикл с условием — while (offset-dist > ValueType(0.001)*CFL && mParent->checkInterrupter())
366   Объявляет — const ValueType delta = openvdb::math::Min(offset-dist, CFL);
367   Обновляет dist операцией += с delta
369   Записывает в mTask значение std::bind(&Filter::offsetImpl, std::placeholders::_1, std::placeholders::_2, copysign(delta, value))
371   Вызывает this->cook(false)
373   Вызывает mParent->track()
376 Вызывает mParent->endInterrupter()
```

<a id="sym-1872400"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvatureImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 385 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::meanCurvatureImpl(const LeafRange & range)
```

Границы Ctags · строки 385–414

```
387 Вызывает mParent->checkInterrupter()
389 Объявляет — const ValueType dx = mParent->voxelSize(), dt = math::Pow2(dx) / ValueType(3.0);
390 Объявляет — math::CurvatureStencil<GridType> stencil(mParent->grid(), dx);
391 Если (mMask)
392   Объявляет — typename AlphaMaskT::FloatType a, b;
393   Объявляет — AlphaMaskT alpha(mParent->grid(), *mMask, mParent->minMask(), mParent->maxMask(), mParent->isMaskInverted());
395   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
396     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
397     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
398       Если (alpha(iter.getCoord(), a, b))
399         Вызывает stencil.moveTo(iter)
400         Объявляет — const ValueType phi0 = *iter, phi1 = phi0 + dt*stencil.meanCurvatureNormGrad();
401         Записывает в buffer[iter.pos()] значение b * phi0 + a * phi1
405 Иначе
406   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
407     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
408     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
409       Вызывает stencil.moveTo(iter)
410       Записывает в buffer[iter.pos()] значение *iter + dt*stencil.meanCurvatureNormGrad()
```

<a id="sym-1872401"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::filletImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 422 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::filletImpl(const LeafRange & range)
```

Границы Ctags · строки 422–460

```
424 Вызывает mParent->checkInterrupter()
426 Объявляет — const ValueType dx = mParent->voxelSize(), dt = math::Pow2(dx) / ValueType(3);
427 Объявляет — math::CurvatureStencil<GridType> stencil(mParent->grid(), dx);
429 Если (mMask)
430   Объявляет — typename AlphaMaskT::FloatType a, b;
431   Объявляет — AlphaMaskT alpha(mParent->grid(), *mMask, mParent->minMask(), mParent->maxMask(), mParent->isMaskInverted());
433   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
434     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
435     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
436       Если (alpha(iter.getCoord(), a, b))
437         Вызывает stencil.moveTo(iter)
439         Объявляет — const ValueType kappa = stencil.principalCurvatures().first;
441         Объявляет — const ValueType phi0 = *iter, phi1 = phi0 + math::Min(ValueType(0), dt*kappa);
443         Записывает в buffer[iter.pos()] значение b * phi0 + a * phi1
447 Иначе
448   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
449     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
450     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
451       Вызывает stencil.moveTo(iter)
453       Объявляет — const ValueType kappa = stencil.principalCurvatures().first;
455       Если (math::isNegative(kappa))
456         Записывает в buffer[iter.pos()] значение *iter + dt*kappa
```

<a id="sym-1872402"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacianImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 471 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::laplacianImpl(const LeafRange & range)
```

Границы Ctags · строки 471–500

```
473 Вызывает mParent->checkInterrupter()
475 Объявляет — const ValueType dx = mParent->voxelSize(), dt = math::Pow2(dx) / ValueType(6.0);
476 Объявляет — math::GradStencil<GridType> stencil(mParent->grid(), dx);
477 Если (mMask)
478   Объявляет — typename AlphaMaskT::FloatType a, b;
479   Объявляет — AlphaMaskT alpha(mParent->grid(), *mMask, mParent->minMask(), mParent->maxMask(), mParent->isMaskInverted());
481   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
482     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
483     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
484       Если (alpha(iter.getCoord(), a, b))
485         Вызывает stencil.moveTo(iter)
486         Объявляет — const ValueType phi0 = *iter, phi1 = phi0 + dt*stencil.laplacian();
487         Записывает в buffer[iter.pos()] значение b * phi0 + a * phi1
491 Иначе
492   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
493     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
494     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
495       Вызывает stencil.moveTo(iter)
496       Записывает в buffer[iter.pos()] значение *iter + dt*stencil.laplacian()
```

<a id="sym-1872403"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offsetImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 505 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::offsetImpl(const LeafRange & range,ValueType offset)
```

Границы Ctags · строки 505–525

```
508 Вызывает mParent->checkInterrupter()
509 Если (mMask)
510   Объявляет — typename AlphaMaskT::FloatType a, b;
511   Объявляет — AlphaMaskT alpha(mParent->grid(), *mMask, mParent->minMask(), mParent->maxMask(), mParent->isMaskInverted());
513   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
514     Цикл — for (VoxelIterT iter = leafIter->beginValueOn(); iter; ++iter)
515       Если (alpha(iter.getCoord(), a, b))
515         Вызывает iter.setValue(*iter + a*offset)
518 Иначе
519   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
520     Цикл — for (VoxelIterT iter = leafIter->beginValueOn(); iter; ++iter)
521       Вызывает iter.setValue(*iter + offset)
```

<a id="sym-1872404"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::medianImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 530 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::medianImpl(const LeafRange & range,int width)
```

Границы Ctags · строки 530–556

```
532 Вызывает mParent->checkInterrupter()
533 Объявляет — typename math::DenseStencil<GridType> stencil(mParent->grid(), width);
534 Если (mMask)
535   Объявляет — typename AlphaMaskT::FloatType a, b;
536   Объявляет — AlphaMaskT alpha(mParent->grid(), *mMask, mParent->minMask(), mParent->maxMask(), mParent->isMaskInverted());
538   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
539     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
540     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
541       Если (alpha(iter.getCoord(), a, b))
542         Вызывает stencil.moveTo(iter)
543         Записывает в buffer[iter.pos()] значение b * (*iter) + a * stencil.median()
547 Иначе
548   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
549     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
550     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
551       Вызывает stencil.moveTo(iter)
552       Записывает в buffer[iter.pos()] значение stencil.median()
```

<a id="sym-1872405"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFilter.h, строка 562 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFilter::Filter::boxImpl(const LeafRange & range,Int32 w)
```

Границы Ctags · строки 562–585

```
564 Вызывает mParent->checkInterrupter()
565 Объявляет — AvgT avg(mParent->grid(), w);
566 Если (mMask)
567   Объявляет — typename AlphaMaskT::FloatType a, b;
568   Объявляет — AlphaMaskT alpha(mParent->grid(), *mMask, mParent->minMask(), mParent->maxMask(), mParent->isMaskInverted());
570   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
571     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
572     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
573       Объявляет — const Coord xyz = iter.getCoord();
574       Если (alpha(xyz, a, b))
574         Записывает в buffer[iter.pos()] значение b * (*iter)+ a * avg(xyz)
577 Иначе
578   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
579     Объявляет — ValueType* buffer = leafIter.buffer(1).data();
580     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
581       Записывает в buffer[iter.pos()] значение avg(iter.getCoord())
```

<a id="sym-1872406"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::LevelSetFracture

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 49 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::LevelSetFracture(InterruptType * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872419)

Комментарий исходника

```
@brief Default constructor

@param interrupter  optional interrupter object
```

<a id="sym-1872407"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::fracture

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 69 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::fracture(GridPtrList & grids,const GridType & cutter,bool segment=false,const Vec3sList * points=nullptr,const QuatsList * rotations=nullptr,bool cutterOverlap=true)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872420)

Комментарий исходника

```
@brief Divide volumes represented by level set grids into multiple,
disjoint pieces by intersecting them with one or more "cutter" volumes,
also represented by level sets.
@details If desired, the process can be applied iteratively, so that
fragments created with one cutter are subdivided by other cutters.

@note  The incoming @a grids and the @a cutter are required to have matching
transforms and narrow band widths!

@param grids          list of grids to fracture. The residuals of the
fractured grids will remain in this list
@param cutter         a level set grid to use as the cutter object
@param segment        toggle to split disjoint fragments into their own grids
@param points         optional list of world space points at which to instance the
cutter object (if null, use the cutter's current position only)
@param rotations      optional list of custom rotations for each cutter instance
@param cutterOverlap  toggle to allow consecutive cutter instances to fracture
previously generated fragments
```

<a id="sym-1872408"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::fragments

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 74 · function

```
GridPtrList & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::fragments()
```

Границы Ctags · строки 74–74

```
74 Возвращает mFragments
```

<a id="sym-1872409"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::clear()
```

Передаёт управление mFragments.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает mFragments.clear()
```

<a id="sym-1872410"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 81 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::operator =(const LevelSetFracture &)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1872411"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::wasInterrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 83 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::wasInterrupted(int percent=-1) const
```

AST · строки 83–85

```
84 Возвращает mInterrupter && mInterrupter->wasInterrupted(percent)
```

<a id="sym-1872412"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::isValidFragment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 87 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::isValidFragment(GridType &) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872421)

<a id="sym-1872413"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::segmentFragments

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 88 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::segmentFragments(GridPtrList &) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872422)

<a id="sym-1872414"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 89 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::process(GridPtrList &,const GridType & cutter)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872423)

<a id="sym-1872415"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::FindMinMaxVoxelValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 110 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::FindMinMaxVoxelValue(const std::vector<const LeafNodeType * > & nodes)
```

AST · строки 110–115

```
111 Инициализирует — : minValue(std::numeric_limits<ValueType>::max()) , maxValue(-minValue) , mNodes(nodes.empty() ? nullptr : &nodes.front())
114 Пустое тело функции.
```

<a id="sym-1872416"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::FindMinMaxVoxelValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 117 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::FindMinMaxVoxelValue(FindMinMaxVoxelValue & rhs,tbb::split)
```

AST · строки 117–122

```
118 Инициализирует — : minValue(std::numeric_limits<ValueType>::max()) , maxValue(-minValue) , mNodes(rhs.mNodes)
121 Пустое тело функции.
```

<a id="sym-1872417"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 124 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 124–132

```
125 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
126   Объявляет — const ValueType* data = mNodes[n]->buffer().data();
127   Цикл — for (Index i = 0; i < LeafNodeType::SIZE; ++i)
128     Записывает в minValue значение std::min(minValue, data[i])
129     Записывает в maxValue значение std::max(maxValue, data[i])
```

<a id="sym-1872418"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 134 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_fracture_internal::FindMinMaxVoxelValue::join(FindMinMaxVoxelValue & rhs)
```

AST · строки 134–137

```
135 Записывает в minValue значение std::min(minValue, rhs.minValue)
136 Записывает в maxValue значение std::max(maxValue, rhs.maxValue)
```

<a id="sym-1872419"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::LevelSetFracture

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 153 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::LevelSetFracture(InterruptType * interrupter)
```

AST · строки 153–157

```
154 Инициализирует — : mInterrupter(interrupter) , mFragments()
156 Пустое тело функции.
```

<a id="sym-1872420"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::fracture

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 162 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::fracture(GridPtrList & grids,const GridType & cutter,bool segmentation,const Vec3sList * points,const QuatsList * rotations,bool cutterOverlap)
```

AST · строки 162–232

```
168 Если (points && points->size() != 0)
171   Объявляет — math::Transform::Ptr originalCutterTransform = cutter.transform().copy();
172   Объявляет — GridType cutterGrid(*const_cast<GridType*>(&cutter), ShallowCopy());
174   Объявляет — const bool hasInstanceRotations = points && rotations && points->size() == rotations->size();
178   Цикл — for (size_t p = 0, P = points->size(); p < P; ++p)
179     Объявляет — int percent = int((float(p) / float(P)) * 100.0);
180     Если (wasInterrupted(percent))
180       Выходит из ближайшего цикла или switch — break;
182     Объявляет — GridType instCutterGrid;
183     Вызывает instCutterGrid.setTransform(originalCutterTransform->copy())
184     Объявляет — math::Transform::Ptr xform = originalCutterTransform->copy();
186     Если (hasInstanceRotations)
187       Объявляет — const Vec3s& rot = (*rotations)[p].eulerAngles(math::XYZ_ROTATION);
188       Вызывает xform->preRotate(rot[0], math::X_AXIS)
189       Вызывает xform->preRotate(rot[1], math::Y_AXIS)
190       Вызывает xform->preRotate(rot[2], math::Z_AXIS)
191       Вызывает xform->postTranslate((*points)[p])
192     Иначе
193       Вызывает xform->postTranslate((*points)[p])
196     Вызывает cutterGrid.setTransform(xform)
200     Если (mInterrupter != nullptr)
202       Если (hasInstanceRotations)
203         Вызывает doResampleToMatch<BoxSampler>(cutterGrid, instCutterGrid, *mInterrupter)
204       Иначе
205         Вызывает doResampleToMatch<PointSampler>(cutterGrid, instCutterGrid, *mInterrupter)
207     Иначе
208       Объявляет — util::NullInterrupter interrupter;
209       Если (hasInstanceRotations)
210         Вызывает doResampleToMatch<BoxSampler>(cutterGrid, instCutterGrid, interrupter)
211       Иначе
212         Вызывает doResampleToMatch<PointSampler>(cutterGrid, instCutterGrid, interrupter)
216     Если (wasInterrupted(percent))
216       Выходит из ближайшего цикла или switch — break;
218     Если (cutterOverlap && !mFragments.empty())
218       Вызывает process(mFragments, instCutterGrid)
219     Вызывает process(grids, instCutterGrid)
222 Иначе
224   Если (cutterOverlap && !mFragments.empty())
224     Вызывает process(mFragments, cutter)
225   Вызывает process(grids, cutter)
228 Если (segmentation)
229   Вызывает segmentFragments(mFragments)
230   Вызывает segmentFragments(grids)
```

<a id="sym-1872421"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::isValidFragment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 237 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::isValidFragment(GridType & grid) const
```

AST · строки 237–261

```
239 Операция — using LeafNodeType = typename GridType::TreeType::LeafNodeType;
241 Если (grid.tree().leafCount() < 9)
243   Объявляет — std::vector<const LeafNodeType*> nodes;
244   Вызывает grid.tree().getNodes(nodes)
246   Объявляет — Index64 activeVoxelCount = 0;
248   Цикл — for (size_t n = 0, N = nodes.size(); n < N; ++n)
249     Обновляет activeVoxelCount операцией += с nodes[n]->onVoxelCount()
252   Если (activeVoxelCount < 27)
252     Возвращает false
254   Объявляет — level_set_fracture_internal::FindMinMaxVoxelValue<LeafNodeType> op(nodes);
255   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, nodes.size()), op)
257   Если ((op.minValue < 0) == (op.maxValue < 0))
257     Возвращает false
260 Возвращает true
```

<a id="sym-1872422"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::segmentFragments

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 266 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::segmentFragments(GridPtrList & grids) const
```

AST · строки 266–281

```
268 Объявляет — GridPtrList newFragments;
270 Цикл — for (GridPtrListIter it = grids.begin(); it != grids.end(); ++it)
272   Объявляет — std::vector<typename GridType::Ptr> segments;
273   Вызывает segmentSDF(*(*it), segments)
275   Цикл — for (size_t n = 0, N = segments.size(); n < N; ++n)
276     Вызывает newFragments.push_back(segments[n])
280 Вызывает grids.swap(newFragments)
```

<a id="sym-1872423"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetFracture.h, строка 286 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetFracture::process(GridPtrList & grids,const GridType & cutter)
```

AST · строки 286–313

```
289 Операция — using GridPtr = typename GridType::Ptr;
290 Объявляет — GridPtrList newFragments;
292 Цикл — for (GridPtrListIter it = grids.begin(); it != grids.end(); ++it)
294   Если (wasInterrupted())
294     Выходит из ближайшего цикла или switch — break;
296   Объявляет — GridPtr& grid = *it;
298   Объявляет — GridPtr fragment = csgIntersectionCopy(*grid, cutter);
299   Если (!isValidFragment(*fragment))
299     Переходит к следующей итерации — continue;
301   Объявляет — GridPtr residual = csgDifferenceCopy(*grid, cutter);
302   Если (!isValidFragment(*residual))
302     Переходит к следующей итерации — continue;
304   Вызывает newFragments.push_back(fragment)
306   Вызывает grid->tree().clear()
307   Вызывает grid->tree().merge(residual->tree())
310 Если (!newFragments.empty())
311   Вызывает mFragments.splice(mFragments.end(), newFragments)
```

<a id="sym-1872424"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetArea

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 44 · prototype

```
Real openvdb::OPENVDB_VERSION_NAME::tools::levelSetArea(const GridType & grid,bool useWorldSpace=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872425"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 56 · prototype

```
Real openvdb::OPENVDB_VERSION_NAME::tools::levelSetVolume(const GridType & grid,bool useWorldSpace=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872426"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetEulerCharacteristic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 66 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::tools::levelSetEulerCharacteristic(const GridType & grid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872427"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetGenus

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 77 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::tools::levelSetGenus(const GridType & grid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872428"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiracDelta::DiracDelta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 87 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DiracDelta::DiracDelta(RealT eps)
```

AST · строки 87–87

```
87 Инициализирует — : mC(0.5/eps), mD(2*math::pi<RealT>()*mC), mE(eps)
87 Пустое тело функции.
```

<a id="sym-1872429"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiracDelta::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 89 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::tools::DiracDelta::operator ()(RealT phi) const
```

AST · строки 89–89

```
89 Возвращает math::Abs(phi) > mE ? 0 : mC*(1+cos(mD*phi))
```

<a id="sym-1872430"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::LevelSetMeasure

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 118 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::LevelSetMeasure(const GridType & grid,InterruptT * interrupt=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872457)

Комментарий исходника

```
@brief Main constructor from a grid
@param grid The level set to be measured.
@param interrupt Optional interrupter.
@throw RuntimeError if the grid is not a level set or if it's empty.
```

<a id="sym-1872431"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 123 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::init(const GridType & grid)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872458)

Комментарий исходника

```
@brief Re-initialize using the specified grid.
@param grid The level set to be measured.
@throw RuntimeError if the grid is not a level set or if it's empty.
```

<a id="sym-1872432"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::~LevelSetMeasure

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 126 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::~LevelSetMeasure()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1872433"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::getGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 129 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::getGrainSize() const
```

AST · строки 129–129

```
129 Возвращает mGrainSize
```

<a id="sym-1872434"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::setGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 133 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::setGrainSize(int grainsize)
```

Выполняет присваивание mGrainSize из grainsize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в mGrainSize значение grainsize
```

<a id="sym-1872435"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::area

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 138 · prototype

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::area(bool useWorldUnits=true)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872459)

Комментарий исходника

```
@brief Compute the surface area of the level set.
@param useWorldUnits Specifies if the result is in world or voxel units.
@note Performs internal caching so only the initial call incurs actual computation.
```

<a id="sym-1872436"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::volume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 143 · prototype

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::volume(bool useWorldUnits=true)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872460)

Комментарий исходника

```
@brief Compute the volume of the level set surface.
@param useWorldUnits Specifies if the result is in world or voxel units.
@note Performs internal caching so only the initial call incurs actual computation.
```

<a id="sym-1872437"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totMeanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 148 · prototype

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totMeanCurvature(bool useWorldUnits=true)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872461)

Комментарий исходника

```
@brief Compute the total mean curvature of the level set surface.
@param useWorldUnits Specifies if the result is in world or voxel units.
@note Performs internal caching so only the initial call incurs actual computation.
```

<a id="sym-1872438"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totGaussianCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 153 · prototype

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totGaussianCurvature(bool useWorldUnits=true)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872462)

Комментарий исходника

```
@brief Compute the total gaussian curvature of the level set surface.
@param useWorldUnits Specifies if the result is in world or voxel units.
@note Performs internal caching so only the initial call incurs actual computation.
```

<a id="sym-1872439"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::avgMeanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 158 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::avgMeanCurvature(bool useWorldUnits=true)
```

AST · строки 158–158

```
158 Возвращает this->totMeanCurvature(useWorldUnits) / this->area(useWorldUnits)
```

<a id="sym-1872440"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::avgGaussianCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 163 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::avgGaussianCurvature(bool useWorldUnits=true)
```

AST · строки 163–163

```
163 Возвращает this->totGaussianCurvature(useWorldUnits) / this->area(useWorldUnits)
```

<a id="sym-1872441"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::eulerCharacteristic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 167 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::eulerCharacteristic()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872463)

Комментарий исходника

```
@brief Compute the Euler characteristic of the level set surface.
@note Performs internal caching so only the initial call incurs actual computation.
```

<a id="sym-1872442"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::genus

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 172 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::genus()
```

AST · строки 172–172

```
172 Возвращает 1 - this->eulerCharacteristic()/2
```

<a id="sym-1872443"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::LevelSetMeasure

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 184 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::LevelSetMeasure(const LevelSetMeasure &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1872444"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 185 · prototype

```
LevelSetMeasure & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::operator =(const LevelSetMeasure &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872445"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::checkInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 196 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::checkInterrupter()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872464)

Комментарий исходника

```
@brief Return false if the process was interrupted
```

<a id="sym-1872446"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 200 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea(LevelSetMeasure * parent)
```

AST · строки 200–212

```
200 Инициализирует — : mParent(parent), mStencil(*mParent->mGrid)
202 Если (parent->mInterrupter)
202   Вызывает parent->mInterrupter->start("Measuring area and volume of level set")
203 Если (parent->mGrainSize>0)
204   Вызывает tbb::parallel_for(parent->mLeafs->leafRange(parent->mGrainSize), *this)
205 Иначе
206   Вызывает (*this)(parent->mLeafs->leafRange())
208 Вызывает tbb::parallel_invoke([&](){parent->mArea = parent->reduce(0);}, [&](){parent->mVolume = parent->reduce(1)/3.0;})
210 Записывает в parent->mUpdateArea значение false
211 Если (parent->mInterrupter)
211   Вызывает parent->mInterrupter->end()
```

<a id="sym-1872447"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea::__anonc25ce4de0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 208 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea::__anonc25ce4de0102()
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — [&]
208 Записывает в parent->mArea значение parent->reduce(0)
```

<a id="sym-1872448"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea::__anonc25ce4de0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 209 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea::__anonc25ce4de0202()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [&]
209 Записывает в parent->mVolume значение parent->reduce(1)/3.0
```

<a id="sym-1872449"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 213 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::MeasureArea(const MeasureArea & other)
```

AST · строки 213–213

```
213 Инициализирует — : mParent(other.mParent), mStencil(*mParent->mGrid)
213 Пустое тело функции.
```

<a id="sym-1872450"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 214 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::operator ()(const LeafRange & range) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872465)

<a id="sym-1872451"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 221 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures(LevelSetMeasure * parent)
```

AST · строки 221–233

```
221 Инициализирует — : mParent(parent), mStencil(*mParent->mGrid)
223 Если (parent->mInterrupter)
223   Вызывает parent->mInterrupter->start("Measuring curvatures of level set")
224 Если (parent->mGrainSize>0)
225   Вызывает tbb::parallel_for(parent->mLeafs->leafRange(parent->mGrainSize), *this)
226 Иначе
227   Вызывает (*this)(parent->mLeafs->leafRange())
229 Вызывает tbb::parallel_invoke([&](){parent->mTotMeanCurvature = parent->reduce(0);}, [&](){parent->mTotGausCurvature = parent->reduce(1);})
231 Записывает в parent->mUpdateCurvature значение false
232 Если (parent->mInterrupter)
232   Вызывает parent->mInterrupter->end()
```

<a id="sym-1872452"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures::__anonc25ce4de0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 229 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures::__anonc25ce4de0302()
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — [&]
229 Записывает в parent->mTotMeanCurvature значение parent->reduce(0)
```

<a id="sym-1872453"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures::__anonc25ce4de0402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 230 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures::__anonc25ce4de0402()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [&]
230 Записывает в parent->mTotGausCurvature значение parent->reduce(1)
```

<a id="sym-1872454"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 234 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::MeasureCurvatures(const MeasureCurvatures & other)
```

AST · строки 234–234

```
234 Инициализирует — : mParent(other.mParent), mStencil(*mParent->mGrid)
234 Пустое тело функции.
```

<a id="sym-1872455"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 235 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::operator ()(const LeafRange & range) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872466)

<a id="sym-1872456"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::reduce

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 240 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::reduce(int offset)
```

AST · строки 240–247

```
242 Объявляет — double *first = mBuffer.get() + offset*mLeafs->leafCount(), *last = first + mLeafs->leafCount();
243 Вызывает tbb::parallel_sort(first, last)
244 Объявляет — Real sum = 0.0;
245 Цикл с условием — while(first != last)
245   Обновляет sum операцией += с *first++
246 Возвращает sum
```

<a id="sym-1872457"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::LevelSetMeasure

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 254 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::LevelSetMeasure(const GridType & grid,InterruptT * interrupt)
```

AST · строки 254–259

```
255 Инициализирует — : mInterrupter(interrupt) , mGrainSize(1)
258 Вызывает this->init(grid)
```

<a id="sym-1872458"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 263 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::init(const GridType & grid)
```

AST · строки 263–283

```
265 Если (!grid.hasUniformVoxels())
266   Вызывает OPENVDB_THROW(RuntimeError, "The transform must have uniform scale for the LevelSetMeasure to function")
269 Если (grid.getGridClass() != GRID_LEVEL_SET)
270   Вызывает OPENVDB_THROW(RuntimeError, "LevelSetMeasure only supports level sets;" " try setting the grid class to \"level set\"")
274 Если (grid.empty())
275   Вызывает OPENVDB_THROW(RuntimeError, "LevelSetMeasure does not support empty grids;")
278 Записывает в mGrid значение &grid
279 Записывает в mDx значение grid.voxelSize()[0]
280 Записывает в mLeafs значение std::make_unique<ManagerType>(mGrid->tree())
281 Записывает в mBuffer значение std::make_unique<double[]>(2*mLeafs->leafCount())
282 Записывает в mUpdateArea значение mUpdateCurvature = true
```

<a id="sym-1872459"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::area

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 287 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::area(bool useWorldUnits)
```

AST · строки 287–293

```
289 Если (mUpdateArea)
289   Объявляет — MeasureArea m(this);
289 Операция — ;
290 Объявляет — double area = mArea;
291 Если (useWorldUnits)
291   Обновляет area операцией *= с math::Pow2(mDx)
292 Возвращает area
```

<a id="sym-1872460"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::volume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 297 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::volume(bool useWorldUnits)
```

AST · строки 297–303

```
299 Если (mUpdateArea)
299   Объявляет — MeasureArea m(this);
299 Операция — ;
300 Объявляет — double volume = mVolume;
301 Если (useWorldUnits)
301   Обновляет volume операцией *= с math::Pow3(mDx)
302 Возвращает volume
```

<a id="sym-1872461"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totMeanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 307 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totMeanCurvature(bool useWorldUnits)
```

AST · строки 307–311

```
309 Если (mUpdateCurvature)
309   Объявляет — MeasureCurvatures m(this);
309 Операция — ;
310 Возвращает mTotMeanCurvature * (useWorldUnits ? mDx : 1)
```

<a id="sym-1872462"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totGaussianCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 315 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::totGaussianCurvature(bool)
```

AST · строки 315–319

```
317 Если (mUpdateCurvature)
317   Объявляет — MeasureCurvatures m(this);
317 Операция — ;
318 Возвращает mTotGausCurvature
```

<a id="sym-1872463"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::eulerCharacteristic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 323 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::eulerCharacteristic()
```

AST · строки 323–327

```
325 Объявляет — const Real x = this->totGaussianCurvature(true) / (2.0*math::pi<Real>());
326 Возвращает int(math::Round( x ))
```

<a id="sym-1872464"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::checkInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 333 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::checkInterrupter()
```

AST · строки 333–340

```
335 Если (util::wasInterrupted(mInterrupter))
336   Вызывает thread::cancelGroupExecution()
337   Возвращает false
339 Возвращает true
```

<a id="sym-1872465"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 345 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureArea::operator ()(const LeafRange & range) const
```

AST · строки 345–370

```
347 Операция — using Vec3T = math::Vec3<ValueType>;
349 Вызывает mParent->checkInterrupter()
350 Объявляет — const Real invDx = 1.0/mParent->mDx;
351 Объявляет — const DiracDelta<Real> DD(1.5);
352 Объявляет — const size_t leafCount = mParent->mLeafs->leafCount();
353 Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
354   Объявляет — Real sumA = 0, sumV = 0;
355   Цикл — for (VoxelCIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
356     Объявляет — const Real dd = DD(invDx * (*voxelIter));
357     Если (dd > 0.0)
358       Вызывает mStencil.moveTo(voxelIter)
359       Объявляет — const Coord& p = mStencil.getCenterCoord();
360       Объявляет — const Vec3T g = mStencil.gradient();
361       Обновляет sumA операцией += с dd*g.length()
362       Обновляет sumV операцией += с dd*(g[0]*Real(p[0]) + g[1]*Real(p[1]) + g[2]*Real(p[2]))
365   Объявляет — double* ptr = mParent->mBuffer.get() + leafIter.pos();
366   Записывает в *ptr значение sumA
367   Обновляет ptr операцией += с leafCount
368   Записывает в *ptr значение sumV
```

<a id="sym-1872466"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 375 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMeasure::MeasureCurvatures::operator ()(const LeafRange & range) const
```

AST · строки 375–402

```
377 Операция — using Vec3T = math::Vec3<ValueType>;
379 Вызывает mParent->checkInterrupter()
380 Объявляет — const Real dx = mParent->mDx, dx2=dx*dx, invDx = 1.0/dx;
381 Объявляет — const DiracDelta<Real> DD(1.5);
382 Объявляет — ValueType mean, gauss;
383 Объявляет — const size_t leafCount = mParent->mLeafs->leafCount();
384 Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
385   Объявляет — Real sumM = 0, sumG = 0;
386   Цикл — for (VoxelCIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
387     Объявляет — const Real dd = DD(invDx * (*voxelIter));
388     Если (dd > 0.0)
389       Вызывает mStencil.moveTo(voxelIter)
390       Объявляет — const Vec3T g = mStencil.gradient();
391       Объявляет — const Real dA = dd*g.length();
392       Вызывает mStencil.curvatures(mean, gauss)
393       Обновляет sumM операцией += с dA*mean*dx
394       Обновляет sumG операцией += с dA*gauss*dx2
397   Объявляет — double* ptr = mParent->mBuffer.get() + leafIter.pos();
398   Записывает в *ptr значение sumM
399   Обновляет ptr операцией += с leafCount
400   Записывает в *ptr значение sumG
```

<a id="sym-1872467"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetArea

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 412 · function

```
std::enable_if<std::is_floating_point<typename GridT::ValueType>::value,Real>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetArea(const GridT & grid,bool useWorldUnits)
```

AST · строки 412–416

```
414 Объявляет — LevelSetMeasure<GridT> m(grid);
415 Возвращает m.area(useWorldUnits)
```

<a id="sym-1872468"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetArea

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 421 · function

```
std::enable_if<!std::is_floating_point<typename GridT::ValueType>::value,Real>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetArea(const GridT &,bool)
```

Передаёт управление OPENVDB_THROW с аргументами TypeError, "level set area is supported only for scalar, floating-point grids". Сам вызов записан как отдельная инструкция.

AST · строки 421–425

```
423 Вызывает OPENVDB_THROW(TypeError, "level set area is supported only for scalar, floating-point grids")
```

<a id="sym-1872469"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetArea

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 432 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::levelSetArea(const GridT & grid,bool useWorldUnits)
```

AST · строки 432–435

```
434 Возвращает doLevelSetArea<GridT>(grid, useWorldUnits)
```

<a id="sym-1872470"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 445 · function

```
std::enable_if<std::is_floating_point<typename GridT::ValueType>::value,Real>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetVolume(const GridT & grid,bool useWorldUnits)
```

AST · строки 445–449

```
447 Объявляет — LevelSetMeasure<GridT> m(grid);
448 Возвращает m.volume(useWorldUnits)
```

<a id="sym-1872471"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 454 · function

```
std::enable_if<!std::is_floating_point<typename GridT::ValueType>::value,Real>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetVolume(const GridT &,bool)
```

Передаёт управление OPENVDB_THROW с аргументами TypeError, "level set volume is supported only for scalar, floating-point grids". Сам вызов записан как отдельная инструкция.

AST · строки 454–458

```
456 Вызывает OPENVDB_THROW(TypeError, "level set volume is supported only for scalar, floating-point grids")
```

<a id="sym-1872472"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 465 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::levelSetVolume(const GridT & grid,bool useWorldUnits)
```

AST · строки 465–468

```
467 Возвращает doLevelSetVolume<GridT>(grid, useWorldUnits)
```

<a id="sym-1872473"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetEulerCharacteristic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 478 · function

```
std::enable_if<std::is_floating_point<typename GridT::ValueType>::value,int>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetEulerCharacteristic(const GridT & grid)
```

AST · строки 478–482

```
480 Объявляет — LevelSetMeasure<GridT> m(grid);
481 Возвращает m.eulerCharacteristic()
```

<a id="sym-1872474"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetEulerCharacteristic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 487 · function

```
std::enable_if<!std::is_floating_point<typename GridT::ValueType>::value,int>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetEulerCharacteristic(const GridT &)
```

Передаёт управление OPENVDB_THROW с аргументами TypeError, "level set euler characteristic is supported only for scalar, floating-point grids". Сам вызов записан как отдельная инструкция.

AST · строки 487–491

```
489 Вызывает OPENVDB_THROW(TypeError, "level set euler characteristic is supported only for scalar, floating-point grids")
```

<a id="sym-1872475"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetEulerCharacteristic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 499 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::levelSetEulerCharacteristic(const GridT & grid)
```

Возвращает результат doLevelSetEulerCharacteristic с аргументами grid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает doLevelSetEulerCharacteristic(grid)
```

<a id="sym-1872476"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetEuler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 512 · function

```
std::enable_if<std::is_floating_point<typename GridT::ValueType>::value,int>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetEuler(const GridT & grid)
```

AST · строки 512–517

```
514 Объявляет — LevelSetMeasure<GridT> m(grid);
515 Возвращает m.eulerCharacteristics()
```

<a id="sym-1872477"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetGenus

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 522 · function

```
std::enable_if<std::is_floating_point<typename GridT::ValueType>::value,int>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetGenus(const GridT & grid)
```

AST · строки 522–526

```
524 Объявляет — LevelSetMeasure<GridT> m(grid);
525 Возвращает m.genus()
```

<a id="sym-1872478"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetGenus

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 531 · function

```
std::enable_if<!std::is_floating_point<typename GridT::ValueType>::value,int>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetGenus(const GridT &)
```

Передаёт управление OPENVDB_THROW с аргументами TypeError, "level set genus is supported only for scalar, floating-point grids". Сам вызов записан как отдельная инструкция.

AST · строки 531–535

```
533 Вызывает OPENVDB_THROW(TypeError, "level set genus is supported only for scalar, floating-point grids")
```

<a id="sym-1872479"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetGenus

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 542 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::levelSetGenus(const GridT & grid)
```

Возвращает результат doLevelSetGenus с аргументами grid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает doLevelSetGenus(grid)
```

<a id="sym-1872480"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::OPENVDB_REAL_TREE_INSTANTIATE

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMeasure.h, строка 566 · prototype

```
_FUNCTION openvdb::OPENVDB_VERSION_NAME::tools::OPENVDB_REAL_TREE_INSTANTIATE(_FUNCTION)
```

[Одноимённые определения макроса](macros.md#macro-1611)

<a id="sym-1872481"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::LevelSetMorphing

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 59 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::LevelSetMorphing(GridT & sourceGrid,const GridT & targetGrid,InterruptT * interrupt=nullptr)
```

AST · строки 59–69

```
60 Инициализирует — : mTracker(sourceGrid, interrupt) , mTarget(&targetGrid) , mMask(nullptr) , mSpatialScheme(math::HJWENO5_BIAS) , mTemporalScheme(math::TVD_RK2) , mMinMask(0) , mDeltaMask(1) , mInvertMask(false)
68 Пустое тело функции.
```

<a id="sym-1872482"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::~LevelSetMorphing

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 71 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::~LevelSetMorphing()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1872483"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTarget

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 74 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTarget(const GridT & targetGrid)
```

AST · строки 74–74

```
74 Записывает в mTarget значение &targetGrid
```

<a id="sym-1872484"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setAlphaMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setAlphaMask(const GridT & maskGrid)
```

AST · строки 77–77

```
77 Записывает в mMask значение &maskGrid
```

<a id="sym-1872485"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 80 · function

```
math::BiasedGradientScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getSpatialScheme() const
```

AST · строки 80–80

```
80 Возвращает mSpatialScheme
```

<a id="sym-1872486"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 82 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setSpatialScheme(math::BiasedGradientScheme scheme)
```

Выполняет присваивание mSpatialScheme из scheme. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в mSpatialScheme значение scheme
```

<a id="sym-1872487"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 85 · function

```
math::TemporalIntegrationScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getTemporalScheme() const
```

AST · строки 85–85

```
85 Возвращает mTemporalScheme
```

<a id="sym-1872488"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 87 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTemporalScheme(math::TemporalIntegrationScheme scheme)
```

Выполняет присваивание mTemporalScheme из scheme. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в mTemporalScheme значение scheme
```

<a id="sym-1872489"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getTrackerSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 90 · function

```
math::BiasedGradientScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getTrackerSpatialScheme() const
```

Возвращает результат mTracker.getSpatialScheme без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает mTracker.getSpatialScheme()
```

<a id="sym-1872490"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTrackerSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 95 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTrackerSpatialScheme(math::BiasedGradientScheme scheme)
```

Передаёт управление mTracker.setSpatialScheme с аргументами scheme. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает mTracker.setSpatialScheme(scheme)
```

<a id="sym-1872491"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getTrackerTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 100 · function

```
math::TemporalIntegrationScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getTrackerTemporalScheme() const
```

Возвращает результат mTracker.getTemporalScheme без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает mTracker.getTemporalScheme()
```

<a id="sym-1872492"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTrackerTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 105 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setTrackerTemporalScheme(math::TemporalIntegrationScheme scheme)
```

Передаёт управление mTracker.setTemporalScheme с аргументами scheme. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает mTracker.setTemporalScheme(scheme)
```

<a id="sym-1872493"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getNormCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 110 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getNormCount() const
```

Возвращает результат mTracker.getNormCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает mTracker.getNormCount()
```

<a id="sym-1872494"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setNormCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 112 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setNormCount(int n)
```

Передаёт управление mTracker.setNormCount с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает mTracker.setNormCount(n)
```

<a id="sym-1872495"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 115 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::getGrainSize() const
```

Возвращает результат mTracker.getGrainSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает mTracker.getGrainSize()
```

<a id="sym-1872496"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 118 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setGrainSize(int grainsize)
```

Передаёт управление mTracker.setGrainSize с аргументами grainsize. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает mTracker.setGrainSize(grainsize)
```

<a id="sym-1872497"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::minMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 122 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::minMask() const
```

AST · строки 122–122

```
122 Возвращает mMinMask
```

<a id="sym-1872498"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::maxMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 126 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::maxMask() const
```

AST · строки 126–126

```
126 Возвращает mDeltaMask + mMinMask
```

<a id="sym-1872499"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setMaskRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 135 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::setMaskRange(ValueType min,ValueType max)
```

AST · строки 135–140

```
137 Если (!(min < max))
137   Вызывает OPENVDB_THROW(ValueError, "Invalid mask range (expects min < max)")
138 Записывает в mMinMask значение min
139 Записывает в mDeltaMask значение max-min
```

<a id="sym-1872500"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::isMaskInverted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 144 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::isMaskInverted() const
```

AST · строки 144–144

```
144 Возвращает mInvertMask
```

<a id="sym-1872501"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::invertMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 147 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::invertMask(bool invert=true)
```

Выполняет присваивание mInvertMask из invert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в mInvertMask значение invert
```

<a id="sym-1872502"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 153 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872525)

Комментарий исходника

```
@brief Advect the level set from its current time, @a time0, to its
final time, @a time1. If @a time0 > @a time1, perform backward advection.

@return the number of CFL iterations used to advect from @a time0 to @a time1
```

<a id="sym-1872503"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::LevelSetMorphing

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 158 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::LevelSetMorphing(const LevelSetMorphing &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1872504"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 159 · prototype

```
LevelSetMorphing & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::operator =(const LevelSetMorphing &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872505"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 162 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect1(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872526)

<a id="sym-1872506"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 166 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect2(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872527)

<a id="sym-1872507"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 171 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect3(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872528)

<a id="sym-1872508"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 186 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph(LevelSetMorphing<GridT,InterruptT> & parent)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872529)

Комментарий исходника

```
Main constructor
```

<a id="sym-1872509"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 188 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph(const Morph & other)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872530)

Комментарий исходника

```
Shallow copy constructor called by tbb::parallel_for() threads
```

<a id="sym-1872510"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 190 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph(Morph & other,tbb::split)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872531)

Комментарий исходника

```
Shallow copy constructor called by tbb::parallel_reduce() threads
```

<a id="sym-1872511"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::~Morph

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 192 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::~Morph()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1872512"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 195 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::advect(ValueType time0,ValueType time1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872532)

Комментарий исходника

```
Advect the level set from its current time, time0, to its final time, time1.
@return number of CFL iterations
```

<a id="sym-1872513"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 197 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::operator ()(const LeafRange & r) const
```

AST · строки 197–201

```
199 Если (mTask)
199   Вызывает mTask(const_cast<Morph*>(this), r)
200 Иначе
200   Вызывает OPENVDB_THROW(ValueError, "task is undefined - don\'t call this method directly")
```

<a id="sym-1872514"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 203 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::operator ()(const LeafRange & r)
```

AST · строки 203–207

```
205 Если (mTask)
205   Вызывает mTask(this, r)
206 Иначе
206   Вызывает OPENVDB_THROW(ValueError, "task is undefined - don\'t call this method directly")
```

<a id="sym-1872515"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 209 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::join(const Morph & other)
```

AST · строки 209–209

```
209 Записывает в mMaxAbsS значение math::Max(mMaxAbsS, other.mMaxAbsS)
```

<a id="sym-1872516"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 214 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::cook(ThreadingMode mode,size_t swapBuffer=0)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872536)

Комментарий исходника

```
method calling tbb
```

<a id="sym-1872517"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleSpeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 217 · prototype

```
GridT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleSpeed(ValueType time0,ValueType time1,Index speedBuffer)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872533)

Комментарий исходника

```
Sample field and return the CFT time step
```

<a id="sym-1872518"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleXformedSpeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 218 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleXformedSpeed(const LeafRange & r,Index speedBuffer)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872534)

<a id="sym-1872519"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleAlignedSpeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 219 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleAlignedSpeed(const LeafRange & r,Index speedBuffer)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872535)

<a id="sym-1872520"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 224 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler(const LeafRange &,ValueType,Index,Index,Index)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872537)

Комментарий исходника

```
Convex combination of Phi and a forward Euler advection steps:
Phi(result) = alpha * Phi(phi) + (1-alpha) * (Phi(0) - dt * Speed(speed)*|Grad[Phi(0)]|);
```

<a id="sym-1872521"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 225 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler01(const LeafRange & r,ValueType t,Index s)
```

AST · строки 225–225

```
225 Вызывает this->euler<0,1>(r,t,0,1,s)
```

<a id="sym-1872522"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler12

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 226 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler12(const LeafRange & r,ValueType t)
```

AST · строки 226–226

```
226 Вызывает this->euler<1,2>(r, t, 1, 1, 2)
```

<a id="sym-1872523"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler34

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 227 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler34(const LeafRange & r,ValueType t)
```

AST · строки 227–227

```
227 Вызывает this->euler<3,4>(r, t, 1, 2, 3)
```

<a id="sym-1872524"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler13

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 228 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler13(const LeafRange & r,ValueType t)
```

AST · строки 228–228

```
228 Вызывает this->euler<1,3>(r, t, 1, 2, 3)
```

<a id="sym-1872525"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 241 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect(ValueType time0,ValueType time1)
```

AST · строки 241–262

```
243 Выбор ветви — switch (mSpatialScheme)
244   Ветка math::FIRST_BIAS
245     Возвращает this->advect1<math::FIRST_BIAS >(time0, time1)
252   Ветка math::HJWENO5_BIAS
253     Возвращает this->advect1<math::HJWENO5_BIAS>(time0, time1)
254   Ветка math::SECOND_BIAS
255   Ветка math::THIRD_BIAS
256   Ветка math::WENO5_BIAS
257   Ветка math::UNKNOWN_BIAS
258   Ветка default
259     Вызывает OPENVDB_THROW(ValueError, "Spatial difference scheme not supported!")
261 Возвращает 0
```

<a id="sym-1872526"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 267 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect1(ValueType time0,ValueType time1)
```

AST · строки 267–281

```
269 Выбор ветви — switch (mTemporalScheme)
270   Ветка math::TVD_RK1
271     Возвращает this->advect2<SpatialScheme, math::TVD_RK1>(time0, time1)
272   Ветка math::TVD_RK2
273     Возвращает this->advect2<SpatialScheme, math::TVD_RK2>(time0, time1)
274   Ветка math::TVD_RK3
275     Возвращает this->advect2<SpatialScheme, math::TVD_RK3>(time0, time1)
276   Ветка math::UNKNOWN_TIS
277   Ветка default
278     Вызывает OPENVDB_THROW(ValueError, "Temporal integration scheme not supported!")
280 Возвращает 0
```

<a id="sym-1872527"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 287 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect2(ValueType time0,ValueType time1)
```

AST · строки 287–303

```
289 Объявляет — const math::Transform& trans = mTracker.grid().transform();
290 Если (trans.mapType() == math::UniformScaleMap::mapType())
291   Возвращает this->advect3<SpatialScheme, TemporalScheme, math::UniformScaleMap>(time0, time1)
292 Иначе
292   Если (trans.mapType() == math::UniformScaleTranslateMap::mapType())
293     Возвращает this->advect3<SpatialScheme, TemporalScheme, math::UniformScaleTranslateMap>( time0, time1)
295   Иначе
295     Если (trans.mapType() == math::UnitaryMap::mapType())
296       Возвращает this->advect3<SpatialScheme, TemporalScheme, math::UnitaryMap >(time0, time1)
297     Иначе
297       Если (trans.mapType() == math::TranslationMap::mapType())
298         Возвращает this->advect3<SpatialScheme, TemporalScheme, math::TranslationMap>(time0, time1)
299       Иначе
300         Вызывает OPENVDB_THROW(ValueError, "MapType not supported!")
302 Возвращает 0
```

<a id="sym-1872528"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 310 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::advect3(ValueType time0,ValueType time1)
```

AST · строки 310–314

```
312 Объявляет — Morph<MapT, SpatialScheme, TemporalScheme> tmp(*this);
313 Возвращает tmp.advect(time0, time1)
```

<a id="sym-1872529"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 325 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph(LevelSetMorphing<GridT,InterruptT> & parent)
```

AST · строки 325–331

```
326 Инициализирует — : mParent(&parent) , mMinAbsS(ValueType(1e-6)) , mMap(parent.mTracker.grid().transform().template constMap<MapT>().get()) , mTask(nullptr)
330 Пустое тело функции.
```

<a id="sym-1872530"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 339 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph(const Morph & other)
```

AST · строки 339–346

```
340 Инициализирует — : mParent(other.mParent) , mMinAbsS(other.mMinAbsS) , mMaxAbsS(other.mMaxAbsS) , mMap(other.mMap) , mTask(other.mTask)
345 Пустое тело функции.
```

<a id="sym-1872531"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 354 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::Morph(Morph & other,tbb::split)
```

AST · строки 354–361

```
355 Инициализирует — : mParent(other.mParent) , mMinAbsS(other.mMinAbsS) , mMaxAbsS(other.mMaxAbsS) , mMap(other.mMap) , mTask(other.mTask)
360 Пустое тело функции.
```

<a id="sym-1872532"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 369 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::advect(ValueType time0,ValueType time1)
```

AST с фрагментами · строки 369–445

```
371 Операция — namespace ph = std::placeholders;
375 Объявляет — static const Index auxBuffers = 1 + (TemporalScheme == math::TVD_RK3 ? 2 : 1);
376 Объявляет — size_t countCFL = 0;
377 Цикл с условием — while (time0 < time1 && mParent->mTracker.checkInterrupter())
378   Вызывает mParent->mTracker.leafs().rebuildAuxBuffers(auxBuffers)
380   Объявляет — const ValueType dt = this->sampleSpeed(time0, time1, auxBuffers);
381   Если ( math::isZero(dt) )
381     Выходит из ближайшего цикла или switch — break;
383   Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN //switch is resolved at compile-time
434   Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END time0 += dt;
437   Операция — ++countCFL
438   Вызывает mParent->mTracker.leafs().removeAuxBuffers()
441   Вызывает mParent->mTracker.track()
444 Возвращает countCFL
```

<a id="sym-1872533"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleSpeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 453 · function

```
GridT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleSpeed(ValueType time0,ValueType time1,Index speedBuffer)
```

AST · строки 453–475

```
455 Операция — namespace ph = std::placeholders;
457 Записывает в mMaxAbsS значение mMinAbsS
458 Объявляет — const size_t leafCount = mParent->mTracker.leafs().leafCount();
459 Если (leafCount==0 || time0 >= time1)
459   Возвращает ValueType(0)
461 Объявляет — const math::Transform& xform = mParent->mTracker.grid().transform();
462 Если (mParent->mTarget->transform() == xform && (mParent->mMask == nullptr || mParent->mMask->transform() == xform))
464   Записывает в mTask значение std::bind(&Morph::sampleAlignedSpeed, ph::_1, ph::_2, speedBuffer)
465 Иначе
466   Записывает в mTask значение std::bind(&Morph::sampleXformedSpeed, ph::_1, ph::_2, speedBuffer)
468 Вызывает this->cook(PARALLEL_REDUCE)
469 Если (math::isApproxEqual(mMinAbsS, mMaxAbsS))
469   Возвращает ValueType(0)
470 Объявляет — static const ValueType CFL = (TemporalScheme == math::TVD_RK1 ? ValueType(0.3) : TemporalScheme == math::TVD_RK2 ? ValueType(0.9) : ValueType(1.0))/math::Sqrt(ValueType(3.0));
473 Объявляет — const ValueType dt = math::Abs(time1 - time0), dx = mParent->mTracker.voxelSize();
474 Возвращает math::Min(dt, ValueType(CFL*dx/mMaxAbsS))
```

<a id="sym-1872534"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleXformedSpeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 483 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleXformedSpeed(const LeafRange & range,Index speedBuffer)
```

AST · строки 483–525

```
485 Операция — using VoxelIterT = typename LeafType::ValueOnCIter;
486 Операция — using SamplerT = tools::GridSampler<typename GridT::ConstAccessor, tools::BoxSampler>;
488 Объявляет — const MapT& map = *mMap;
489 Вызывает mParent->mTracker.checkInterrupter()
491 Объявляет — typename GridT::ConstAccessor targetAcc = mParent->mTarget->getAccessor();
492 Объявляет — SamplerT target(targetAcc, mParent->mTarget->transform());
493 Если (mParent->mMask == nullptr)
494   Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
495     Объявляет — ValueType* speed = leafIter.buffer(speedBuffer).data();
496     Объявляет — bool isZero = true;
497     Цикл — for (VoxelIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
498       Объявляет — ValueType& s = speed[voxelIter.pos()];
499       Обновляет s операцией -= с target.wsSample(map.applyMap(voxelIter.getCoord().asVec3d()))
500       Если (!math::isApproxZero(s))
500         Записывает в isZero значение false
501       Записывает в mMaxAbsS значение math::Max(mMaxAbsS, math::Abs(s))
503     Если (isZero)
503       Записывает в speed[0] значение std::numeric_limits<ValueType>::max()
505 Иначе
506   Объявляет — const ValueType min = mParent->mMinMask, invNorm = 1.0f/(mParent->mDeltaMask);
507   Объявляет — const bool invMask = mParent->isMaskInverted();
508   Объявляет — typename GridT::ConstAccessor maskAcc = mParent->mMask->getAccessor();
509   Объявляет — SamplerT mask(maskAcc, mParent->mMask->transform());
510   Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
511     Объявляет — ValueType* speed = leafIter.buffer(speedBuffer).data();
512     Объявляет — bool isZero = true;
513     Цикл — for (VoxelIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
514       Объявляет — const Vec3R xyz = map.applyMap(voxelIter.getCoord().asVec3d());
515       Объявляет — const ValueType a = math::SmoothUnitStep((mask.wsSample(xyz)-min)*invNorm);
516       Объявляет — ValueType& s = speed[voxelIter.pos()];
517       Обновляет s операцией -= с target.wsSample(xyz)
518       Обновляет s операцией *= с invMask ? 1 - a : a
519       Если (!math::isApproxZero(s))
519         Записывает в isZero значение false
520       Записывает в mMaxAbsS значение math::Max(mMaxAbsS, math::Abs(s))
522     Если (isZero)
522       Записывает в speed[0] значение std::numeric_limits<ValueType>::max()
```

<a id="sym-1872535"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleAlignedSpeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 533 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::sampleAlignedSpeed(const LeafRange & range,Index speedBuffer)
```

AST · строки 533–572

```
535 Операция — using VoxelIterT = typename LeafType::ValueOnCIter;
537 Вызывает mParent->mTracker.checkInterrupter()
539 Объявляет — typename GridT::ConstAccessor target = mParent->mTarget->getAccessor();
541 Если (mParent->mMask == nullptr)
542   Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
543     Объявляет — ValueType* speed = leafIter.buffer(speedBuffer).data();
544     Объявляет — bool isZero = true;
545     Цикл — for (VoxelIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
546       Объявляет — ValueType& s = speed[voxelIter.pos()];
547       Обновляет s операцией -= с target.getValue(voxelIter.getCoord())
548       Если (!math::isApproxZero(s))
548         Записывает в isZero значение false
549       Записывает в mMaxAbsS значение math::Max(mMaxAbsS, math::Abs(s))
551     Если (isZero)
551       Записывает в speed[0] значение std::numeric_limits<ValueType>::max()
553 Иначе
554   Объявляет — const ValueType min = mParent->mMinMask, invNorm = 1.0f/(mParent->mDeltaMask);
555   Объявляет — const bool invMask = mParent->isMaskInverted();
556   Объявляет — typename GridT::ConstAccessor mask = mParent->mMask->getAccessor();
557   Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
558     Объявляет — ValueType* speed = leafIter.buffer(speedBuffer).data();
559     Объявляет — bool isZero = true;
560     Цикл — for (VoxelIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
561       Объявляет — const Coord ijk = voxelIter.getCoord();
562       Объявляет — const ValueType a = math::SmoothUnitStep((mask.getValue(ijk)-min)*invNorm);
563       Объявляет — ValueType& s = speed[voxelIter.pos()];
564       Обновляет s операцией -= с target.getValue(ijk)
565       Обновляет s операцией *= с invMask ? 1 - a : a
566       Если (!math::isApproxZero(s))
566         Записывает в isZero значение false
567       Записывает в mMaxAbsS значение math::Max(mMaxAbsS, math::Abs(s))
569     Если (isZero)
569       Записывает в speed[0] значение std::numeric_limits<ValueType>::max()
```

<a id="sym-1872536"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 580 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::cook(ThreadingMode mode,size_t swapBuffer)
```

AST · строки 580–601

```
582 Вызывает mParent->mTracker.startInterrupter("Morphing level set")
584 Объявляет — const int grainSize = mParent->mTracker.getGrainSize();
585 Объявляет — const LeafRange range = mParent->mTracker.leafs().leafRange(grainSize);
587 Если (mParent->mTracker.getGrainSize()==0)
588   Вызывает (*this)(range)
589 Иначе
589   Если (mode == PARALLEL_FOR)
590     Вызывает tbb::parallel_for(range, *this)
591   Иначе
591     Если (mode == PARALLEL_REDUCE)
592       Вызывает tbb::parallel_reduce(range, *this)
593     Иначе
594       Вызывает OPENVDB_THROW(ValueError, "expected threading mode " << int(PARALLEL_FOR) << " or " << int(PARALLEL_REDUCE) << ", got " << int(mode))
598 Вызывает mParent->mTracker.leafs().swapLeafBuffer(swapBuffer, grainSize == 0)
600 Вызывает mParent->mTracker.endInterrupter()
```

<a id="sym-1872537"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetMorph.h, строка 610 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetMorphing::Morph::euler(const LeafRange & range,ValueType dt,Index phiBuffer,Index resultBuffer,Index speedBuffer)
```

AST · строки 610–638

```
613 Операция — using SchemeT = math::BIAS_SCHEME<SpatialScheme>;
614 Операция — using StencilT = typename SchemeT::template ISStencil<GridType>::StencilType;
615 Операция — using VoxelIterT = typename LeafType::ValueOnCIter;
616 Операция — using NumGrad = math::GradientNormSqrd<MapT, SpatialScheme>;
618 Объявляет — static const ValueType Alpha = ValueType(Nominator)/ValueType(Denominator);
619 Объявляет — static const ValueType Beta = ValueType(1) - Alpha;
621 Вызывает mParent->mTracker.checkInterrupter()
622 Объявляет — const MapT& map = *mMap;
623 Объявляет — StencilT stencil(mParent->mTracker.grid());
625 Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
626   Объявляет — const ValueType* speed = leafIter.buffer(speedBuffer).data();
627   Если (math::isExactlyEqual(speed[0], std::numeric_limits<ValueType>::max()))
627     Переходит к следующей итерации — continue;
628   Объявляет — const ValueType* phi = leafIter.buffer(phiBuffer).data();
629   Объявляет — ValueType* result = leafIter.buffer(resultBuffer).data();
630   Цикл — for (VoxelIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
631     Объявляет — const Index n = voxelIter.pos();
632     Если (math::isApproxZero(speed[n]))
632       Переходит к следующей итерации — continue;
633     Вызывает stencil.moveTo(voxelIter)
634     Объявляет — const ValueType v = stencil.getValue() - dt * speed[n] * NumGrad::result(map, stencil);
635     Записывает в result[n] значение Nominator ? Alpha * phi[n] + Beta * v : v
```

<a id="sym-1872538"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetPlatonic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 50 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetPlatonic(int faceCount,float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupt=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872550)

<a id="sym-1872539"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetPlatonic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 72 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetPlatonic(int faceCount,float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

AST · строки 72–81

```
79 Объявляет — util::NullInterrupter tmp;
80 Возвращает createLevelSetPlatonic<GridType>(faceCount, scale, center, voxelSize, halfWidth, &tmp)
```

<a id="sym-1872540"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTetrahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 97 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTetrahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupt=nullptr)
```

AST · строки 97–106

```
104 Возвращает createLevelSetPlatonic<GridType, InterruptT>( 4, scale, center, voxelSize, halfWidth, interrupt)
```

<a id="sym-1872541"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTetrahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 119 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTetrahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

AST · строки 119–127

```
125 Объявляет — util::NullInterrupter tmp;
126 Возвращает createLevelSetPlatonic<GridType>(4, scale, center, voxelSize, halfWidth, &tmp)
```

<a id="sym-1872542"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCube

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 143 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCube(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupt=nullptr)
```

AST · строки 143–151

```
150 Возвращает createLevelSetPlatonic<GridType>(6, scale, center, voxelSize, halfWidth, interrupt)
```

<a id="sym-1872543"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCube

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 164 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCube(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

AST · строки 164–172

```
170 Объявляет — util::NullInterrupter tmp;
171 Возвращает createLevelSetPlatonic<GridType>(6, scale, center, voxelSize, halfWidth, &tmp)
```

<a id="sym-1872544"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetOctahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 188 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetOctahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupt=nullptr)
```

AST · строки 188–196

```
195 Возвращает createLevelSetPlatonic<GridType>(8, scale, center, voxelSize, halfWidth, interrupt)
```

<a id="sym-1872545"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetOctahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 209 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetOctahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

AST · строки 209–217

```
215 Объявляет — util::NullInterrupter tmp;
216 Возвращает createLevelSetPlatonic<GridType>(8, scale, center, voxelSize, halfWidth, &tmp)
```

<a id="sym-1872546"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDodecahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 233 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDodecahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupt=nullptr)
```

AST · строки 233–241

```
240 Возвращает createLevelSetPlatonic<GridType>(12, scale, center, voxelSize, halfWidth, interrupt)
```

<a id="sym-1872547"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDodecahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 254 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetDodecahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

AST · строки 254–262

```
260 Объявляет — util::NullInterrupter tmp;
261 Возвращает createLevelSetPlatonic<GridType>(12, scale, center, voxelSize, halfWidth, &tmp)
```

<a id="sym-1872548"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetIcosahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 278 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetIcosahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupt=nullptr)
```

AST · строки 278–286

```
285 Возвращает createLevelSetPlatonic<GridType>(20, scale, center, voxelSize, halfWidth, interrupt)
```

<a id="sym-1872549"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetIcosahedron

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 299 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetIcosahedron(float scale=1.0f,const Vec3f & center=Vec3f (0.0f),float voxelSize=0.1f,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

AST · строки 299–307

```
305 Объявляет — util::NullInterrupter tmp;
306 Возвращает createLevelSetPlatonic<GridType>(20, scale, center, voxelSize, halfWidth, &tmp)
```

<a id="sym-1872550"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetPlatonic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetPlatonic.h, строка 313 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetPlatonic(int faceCount,float scale,const Vec3f & center,float voxelSize,float halfWidth,InterruptT * interrupt)
```

AST · строки 313–475

```
317 Операция — static_assert(std::is_floating_point<typename GridType::ValueType>::value, "level set grids must have scalar, floating-point value types");
320 Объявляет — const math::Transform::Ptr xform = math::Transform::createLinearTransform( voxelSize );
322 Объявляет — std::vector<Vec3f> vtx;
323 Объявляет — std::vector<Vec3I> tri;
324 Объявляет — std::vector<Vec4I> qua;
326 Если (faceCount == 4)
328   Вызывает vtx.push_back( Vec3f( 0.0f, 1.0f, 0.0f) )
329   Вызывает vtx.push_back( Vec3f(-0.942810297f, -0.333329707f, 0.0f) )
330   Вызывает vtx.push_back( Vec3f( 0.471405149f, -0.333329707f, 0.816497624f) )
331   Вызывает vtx.push_back( Vec3f( 0.471405149f, -0.333329707f, -0.816497624f) )
333   Вызывает tri.push_back( Vec3I(0, 2, 3) )
334   Вызывает tri.push_back( Vec3I(0, 3, 1) )
335   Вызывает tri.push_back( Vec3I(0, 1, 2) )
336   Вызывает tri.push_back( Vec3I(1, 3, 2) )
338 Иначе
338   Если (faceCount == 6)
340     Вызывает vtx.push_back( Vec3f(-0.5f, -0.5f, -0.5f) )
341     Вызывает vtx.push_back( Vec3f( 0.5f, -0.5f, -0.5f) )
342     Вызывает vtx.push_back( Vec3f( 0.5f, -0.5f, 0.5f) )
343     Вызывает vtx.push_back( Vec3f(-0.5f, -0.5f, 0.5f) )
344     Вызывает vtx.push_back( Vec3f(-0.5f, 0.5f, -0.5f) )
345     Вызывает vtx.push_back( Vec3f( 0.5f, 0.5f, -0.5f) )
346     Вызывает vtx.push_back( Vec3f( 0.5f, 0.5f, 0.5f) )
347     Вызывает vtx.push_back( Vec3f(-0.5f, 0.5f, 0.5f) )
349     Вызывает qua.push_back( Vec4I(1, 0, 4, 5) )
350     Вызывает qua.push_back( Vec4I(2, 1, 5, 6) )
351     Вызывает qua.push_back( Vec4I(3, 2, 6, 7) )
352     Вызывает qua.push_back( Vec4I(0, 3, 7, 4) )
353     Вызывает qua.push_back( Vec4I(2, 3, 0, 1) )
354     Вызывает qua.push_back( Vec4I(5, 4, 7, 6) )
356   Иначе
356     Если (faceCount == 8)
358       Вызывает vtx.push_back( Vec3f( 0.0f, 0.0f, -1.0f) )
359       Вызывает vtx.push_back( Vec3f( 1.0f, 0.0f, 0.0f) )
360       Вызывает vtx.push_back( Vec3f( 0.0f, 0.0f, 1.0f) )
361       Вызывает vtx.push_back( Vec3f(-1.0f, 0.0f, 0.0f) )
362       Вызывает vtx.push_back( Vec3f( 0.0f,-1.0f, 0.0f) )
363       Вызывает vtx.push_back( Vec3f( 0.0f, 1.0f, 0.0f) )
365       Вызывает tri.push_back( Vec3I(0, 4, 3) )
366       Вызывает tri.push_back( Vec3I(0, 1, 4) )
367       Вызывает tri.push_back( Vec3I(1, 2, 4) )
368       Вызывает tri.push_back( Vec3I(2, 3, 4) )
369       Вызывает tri.push_back( Vec3I(0, 3, 5) )
370       Вызывает tri.push_back( Vec3I(0, 5, 1) )
371       Вызывает tri.push_back( Vec3I(1, 5, 2) )
372       Вызывает tri.push_back( Vec3I(2, 5, 3) )
374     Иначе
374       Если (faceCount == 12)
376         Вызывает vtx.push_back( Vec3f( 0.354437858f, 0.487842113f, -0.789344311f) )
377         Вызывает vtx.push_back( Vec3f( 0.573492587f, -0.186338872f, -0.78934437f) )
378         Вызывает vtx.push_back( Vec3f( 0.0f, -0.603005826f, -0.78934443f) )
379         Вызывает vtx.push_back( Vec3f(-0.573492587f, -0.186338872f, -0.78934437f) )
380         Вызывает vtx.push_back( Vec3f(-0.354437858f, 0.487842113f, -0.789344311f) )
381         Вызывает vtx.push_back( Vec3f(-0.573492587f, 0.789345026f, -0.186338797f) )
382         Вызывает vtx.push_back( Vec3f(-0.927930415f, -0.301502913f, -0.186338872f) )
383         Вызывает vtx.push_back( Vec3f( 0.0f, -0.975683928f, -0.186338902f) )
384         Вызывает vtx.push_back( Vec3f( 0.927930415f, -0.301502913f, -0.186338872f) )
385         Вызывает vtx.push_back( Vec3f( 0.573492587f, 0.789345026f, -0.186338797f) )
386         Вызывает vtx.push_back( Vec3f( 0.0f, 0.975683868f, 0.186338902f) )
387         Вызывает vtx.push_back( Vec3f(-0.927930415f, 0.301502913f, 0.186338872f) )
388         Вызывает vtx.push_back( Vec3f(-0.573492587f, -0.789345026f, 0.186338797f) )
389         Вызывает vtx.push_back( Vec3f( 0.573492587f, -0.789345026f, 0.186338797f) )
390         Вызывает vtx.push_back( Vec3f( 0.927930415f, 0.301502913f, 0.186338872f) )
391         Вызывает vtx.push_back( Vec3f( 0.0f, 0.603005826f, 0.78934443f) )
392         Вызывает vtx.push_back( Vec3f( 0.573492587f, 0.186338872f, 0.78934437f) )
393         Вызывает vtx.push_back( Vec3f( 0.354437858f, -0.487842113f, 0.789344311f) )
394         Вызывает vtx.push_back( Vec3f(-0.354437858f, -0.487842113f, 0.789344311f) )
395         Вызывает vtx.push_back( Vec3f(-0.573492587f, 0.186338872f, 0.78934437f) )
397         Вызывает qua.push_back( Vec4I(0, 1, 2, 3) )
398         Вызывает tri.push_back( Vec3I(0, 3, 4) )
399         Вызывает qua.push_back( Vec4I(0, 4, 5, 10) )
400         Вызывает tri.push_back( Vec3I(0, 10, 9) )
401         Вызывает qua.push_back( Vec4I(0, 9, 14, 8) )
402         Вызывает tri.push_back( Vec3I(0, 8, 1) )
403         Вызывает qua.push_back( Vec4I(1, 8, 13, 7) )
404         Вызывает tri.push_back( Vec3I(1, 7, 2) )
405         Вызывает qua.push_back( Vec4I(2, 7, 12, 6) )
406         Вызывает tri.push_back( Vec3I(2, 6, 3) )
407         Вызывает qua.push_back( Vec4I(3, 6, 11, 5) )
408         Вызывает tri.push_back( Vec3I(3, 5, 4) )
409         Вызывает qua.push_back( Vec4I(5, 11, 19, 15) )
410         Вызывает tri.push_back( Vec3I(5, 15, 10) )
411         Вызывает qua.push_back( Vec4I(6, 12, 18, 19) )
412         Вызывает tri.push_back( Vec3I(6, 19, 11) )
413         Вызывает qua.push_back( Vec4I(7, 13, 17, 18) )
414         Вызывает tri.push_back( Vec3I(7, 18, 12) )
415         Вызывает qua.push_back( Vec4I(8, 14, 16, 17) )
416         Вызывает tri.push_back( Vec3I(8, 17, 13) )
417         Вызывает qua.push_back( Vec4I(9, 10, 15, 16) )
418         Вызывает tri.push_back( Vec3I(9, 16, 14) )
419         Вызывает qua.push_back( Vec4I(15, 19, 18, 17) )
420         Вызывает tri.push_back( Vec3I(15, 17, 16) )
422       Иначе
422         Если (faceCount == 20)
424           Вызывает vtx.push_back( Vec3f(0.0f, 0.0f, -1.0f) )
425           Вызывает vtx.push_back( Vec3f(0.0f, 0.894427359f, -0.447213143f) )
426           Вызывает vtx.push_back( Vec3f(0.850650847f, 0.276393682f, -0.447213203f) )
427           Вызывает vtx.push_back( Vec3f(0.525731206f, -0.723606944f, -0.447213262f) )
428           Вызывает vtx.push_back( Vec3f(-0.525731206f, -0.723606944f, -0.447213262f) )
429           Вызывает vtx.push_back( Vec3f(-0.850650847f, 0.276393682f, -0.447213203f) )
430           Вызывает vtx.push_back( Vec3f(-0.525731206f, 0.723606944f, 0.447213262f) )
431           Вызывает vtx.push_back( Vec3f(-0.850650847f, -0.276393682f, 0.447213203f) )
432           Вызывает vtx.push_back( Vec3f(0.0f, -0.894427359f, 0.447213143f) )
433           Вызывает vtx.push_back( Vec3f(0.850650847f, -0.276393682f, 0.447213203f) )
434           Вызывает vtx.push_back( Vec3f(0.525731206f, 0.723606944f, 0.447213262f) )
435           Вызывает vtx.push_back( Vec3f(0.0f, 0.0f, 1.0f) )
437           Вызывает tri.push_back( Vec3I( 2, 0, 1) )
438           Вызывает tri.push_back( Vec3I( 3, 0, 2) )
439           Вызывает tri.push_back( Vec3I( 4, 0, 3) )
440           Вызывает tri.push_back( Vec3I( 5, 0, 4) )
441           Вызывает tri.push_back( Vec3I( 1, 0, 5) )
442           Вызывает tri.push_back( Vec3I( 6, 1, 5) )
443           Вызывает tri.push_back( Vec3I( 7, 5, 4) )
444           Вызывает tri.push_back( Vec3I( 8, 4, 3) )
445           Вызывает tri.push_back( Vec3I( 9, 3, 2) )
446           Вызывает tri.push_back( Vec3I(10, 2, 1) )
447           Вызывает tri.push_back( Vec3I(10, 1, 6) )
448           Вызывает tri.push_back( Vec3I( 6, 5, 7) )
449           Вызывает tri.push_back( Vec3I( 7, 4, 8) )
450           Вызывает tri.push_back( Vec3I( 8, 3, 9) )
451           Вызывает tri.push_back( Vec3I( 9, 2, 10) )
452           Вызывает tri.push_back( Vec3I( 6, 11, 10) )
453           Вызывает tri.push_back( Vec3I(10, 11, 9) )
454           Вызывает tri.push_back( Vec3I( 9, 11, 8) )
455           Вызывает tri.push_back( Vec3I( 8, 11, 7) )
456           Вызывает tri.push_back( Vec3I( 7, 11, 6) )
458         Иначе
459           Вызывает OPENVDB_THROW(RuntimeError, "Invalid face count")
463 Цикл — for ( size_t i = 0; i<vtx.size(); ++i )
463   Записывает в vtx[i] значение scale * vtx[i] + center
465 Объявляет — typename GridType::Ptr grid;
467 Если (interrupt == nullptr)
468   Объявляет — util::NullInterrupter tmp;
469   Записывает в grid значение meshToLevelSet<GridType>(tmp, *xform, vtx, tri, qua, halfWidth)
470 Иначе
471   Записывает в grid значение meshToLevelSet<GridType>(*interrupt, *xform, vtx, tri, qua, halfWidth)
474 Возвращает grid
```

<a id="sym-1872551"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 61 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild(const GridType & grid,float isovalue=0,float halfWidth=float (LEVEL_SET_HALF_WIDTH),const math::Transform * xform=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872568)

<a id="sym-1872552"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 81 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild(const GridType & grid,float isovalue,float exBandWidth,float inBandWidth,const math::Transform * xform=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872567)

<a id="sym-1872553"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 102 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild(const GridType & grid,float isovalue,float exBandWidth,float inBandWidth,const math::Transform * xform=nullptr,InterruptT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872566)

<a id="sym-1872554"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::PointListTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 117 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::PointListTransform(const PointList & pointsIn,std::vector<Vec3s> & pointsOut,const math::Transform & xform)
```

AST · строки 117–123

```
119 Инициализирует — : mPointsIn(pointsIn) , mPointsOut(&pointsOut) , mXform(xform)
122 Пустое тело функции.
```

<a id="sym-1872555"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::runParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 125 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::runParallel()
```

AST · строки 125–128

```
127 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mPointsOut->size()), *this)
```

<a id="sym-1872556"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::runSerial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 130 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::runSerial()
```

AST · строки 130–133

```
132 Вызывает (*this)(tbb::blocked_range<size_t>(0, mPointsOut->size()))
```

<a id="sym-1872557"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 135 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::internal::PointListTransform::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 135–140

```
137 Цикл — for (size_t n = range.begin(); n < range.end(); ++n)
138   Записывает в (*mPointsOut)[n] значение Vec3s(mXform.worldToIndex(mPointsIn[n]))
```

<a id="sym-1872558"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::PrimCpy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 152 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::PrimCpy(const PolygonPoolList & primsIn,const std::vector<size_t> & indexList,std::vector<Vec4I> & primsOut)
```

AST · строки 152–158

```
154 Инициализирует — : mPrimsIn(primsIn) , mIndexList(indexList) , mPrimsOut(&primsOut)
157 Пустое тело функции.
```

<a id="sym-1872559"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::runParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 160 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::runParallel()
```

AST · строки 160–163

```
162 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mIndexList.size()), *this)
```

<a id="sym-1872560"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::runSerial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 165 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::runSerial()
```

AST · строки 165–168

```
167 Вызывает (*this)(tbb::blocked_range<size_t>(0, mIndexList.size()))
```

<a id="sym-1872561"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 170 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::internal::PrimCpy::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 170–197

```
172 Объявляет — openvdb::Vec4I quad;
173 Записывает в quad[3] значение openvdb::util::INVALID_IDX
174 Объявляет — std::vector<Vec4I>& primsOut = *mPrimsOut;
176 Цикл — for (size_t n = range.begin(); n < range.end(); ++n)
177   Объявляет — size_t index = mIndexList[n];
178   Объявляет — PolygonPool& polygons = mPrimsIn[n];
181   Цикл — for (size_t i = 0, I = polygons.numQuads(); i < I; ++i)
182     Записывает в primsOut[index++] значение polygons.quad(i)
184   Вызывает polygons.clearQuads()
187   Цикл — for (size_t i = 0, I = polygons.numTriangles(); i < I; ++i)
188     Объявляет — const openvdb::Vec3I& triangle = polygons.triangle(i);
189     Записывает в quad[0] значение triangle[0]
190     Записывает в quad[1] значение triangle[1]
191     Записывает в quad[2] значение triangle[2]
192     Записывает в primsOut[index++] значение quad
195   Вызывает polygons.clearTriangles()
```

<a id="sym-1872562"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 224 · function

```
std::enable_if<std::is_floating_point<typename GridType::ValueType>::value,typename GridType::Ptr>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild(const GridType & grid,typename GridType::ValueType iso,typename GridType::ValueType exWidth,typename GridType::ValueType inWidth,const math::Transform * xform,InterruptT * interrupter)
```

AST с фрагментами · строки 224–298

```
228 Объявляет — const float isovalue = float(iso), exBandWidth = float(exWidth), inBandWidth = float(inWidth);
233 Объявляет — tools::VolumeToMesh mesher(isovalue);
234 Вызывает mesher(grid)
236 Объявляет — math::Transform::Ptr transform = (xform != nullptr) ? xform->copy() : grid.transform().copy();
238 Объявляет — std::vector<Vec3s> points(mesher.pointListSize());
241 Объявляет — internal::PointListTransform ptnXForm(mesher.pointList(), points, *transform);
242 Вызывает ptnXForm.runParallel()
243 Вызывает mesher.pointList().reset(nullptr)
246 Объявляет — std::vector<Vec4I> primitives;
249 Объявляет — PolygonPoolList& polygonPoolList = mesher.polygonPoolList();
251 Объявляет — size_t numPrimitives = 0;
252 Объявляет — std::vector<size_t> indexlist(mesher.polygonPoolListSize());
254 Цикл — for (size_t n = 0, N = mesher.polygonPoolListSize(); n < N; ++n)
255   Объявляет — const openvdb::tools::PolygonPool& polygons = polygonPoolList[n];
256   Записывает в indexlist[n] значение numPrimitives
257   Обновляет numPrimitives операцией += с polygons.numQuads()
258   Обновляет numPrimitives операцией += с polygons.numTriangles()
261 Вызывает primitives.resize(numPrimitives)
262 Объявляет — internal::PrimCpy primCpy(polygonPoolList, indexlist, primitives);
263 Вызывает primCpy.runParallel()
266 Объявляет — QuadAndTriangleDataAdapter<Vec3s, Vec4I> mesh(points, primitives);
268 Ветка препроцессора — #if OPENVDB_USE_ORACLE_IN_REBUILD
269   Объявляет — auto backToOldGrid = [&xform, &grid](const Coord& coord) -> openvdb::math::Vec3d { return grid.transform().worldToIndex(xform->indexToWorld(coord)); };
273   Объявляет — auto interiorTest = [acc = grid.getConstAccessor(), &backToOldGrid, &xform](const Coord& coord) -> bool { if (xform == nullptr) { return acc.getValue(coord) <= 0 ? true : false; } else { float value = openvdb::tools::BoxSampler::sample(acc, backToOldGrid(coord)); return value <= 0 ? true : false; } };
283 Если (interrupter)
284   Возвращает meshToVolume<GridType>(*interrupter, mesh, *transform, exBandWidth, inBandWidth, DISABLE_RENORMALIZATION, nullptr #if OPENVDB_USE_ORACLE_IN_REBUILD , interiorTest, EVAL_EVERY_VOXEL #endif )
292 Возвращает meshToVolume<GridType>(mesh, *transform, exBandWidth, inBandWidth, DISABLE_RENORMALIZATION, nullptr #if OPENVDB_USE_ORACLE_IN_REBUILD , interiorTest, EVAL_EVERY_VOXEL #endif )
```

<a id="sym-1872563"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild::__anon599333530102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 269 · function

```
openvdb::math::Vec3d openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild::__anon599333530102(const Coord& coord)
```

Лямбда AST · строки 269–271

```
269 Захват лямбды — [&xform, &grid]
270 Возвращает grid.transform().worldToIndex(xform->indexToWorld(coord))
```

<a id="sym-1872564"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild::__anon599333530202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 273 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild::__anon599333530202(const Coord& coord)
```

Лямбда AST · строки 273–280

```
273 Захват лямбды — [acc = grid.getConstAccessor(), &backToOldGrid, &xform]
274 Если (xform == nullptr)
275   Возвращает acc.getValue(coord) <= 0 ? true : false
276 Иначе
277   Объявляет — float value = openvdb::tools::BoxSampler::sample(acc, backToOldGrid(coord));
278   Возвращает value <= 0 ? true : false
```

<a id="sym-1872565"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 306 · function

```
std::enable_if<!std::is_floating_point<typename GridType::ValueType>::value,typename GridType::Ptr>::type openvdb::OPENVDB_VERSION_NAME::tools::doLevelSetRebuild(const GridType &,typename GridType::ValueType,typename GridType::ValueType,typename GridType::ValueType,const math::Transform *,InterruptT *)
```

Передаёт управление OPENVDB_THROW с аргументами TypeError, "level set rebuild is supported only for scalar, floating-point grids". Сам вызов записан как отдельная инструкция.

AST · строки 306–312

```
310 Вызывает OPENVDB_THROW(TypeError, "level set rebuild is supported only for scalar, floating-point grids")
```

<a id="sym-1872566"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 323 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild(const GridType & grid,float iso,float exWidth,float inWidth,const math::Transform * xform,InterruptT * interrupter)
```

AST · строки 323–333

```
326 Операция — using ValueT = typename GridType::ValueType;
327 Объявляет — ValueT isovalue(zeroVal<ValueT>() + ValueT(iso)), exBandWidth(zeroVal<ValueT>() + ValueT(exWidth)), inBandWidth(zeroVal<ValueT>() + ValueT(inWidth));
332 Возвращает doLevelSetRebuild(grid, isovalue, exBandWidth, inBandWidth, xform, interrupter)
```

<a id="sym-1872567"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 338 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild(const GridType & grid,float iso,float exWidth,float inWidth,const math::Transform * xform)
```

AST · строки 338–349

```
341 Операция — using ValueT = typename GridType::ValueType;
342 Объявляет — ValueT isovalue(zeroVal<ValueT>() + ValueT(iso)), exBandWidth(zeroVal<ValueT>() + ValueT(exWidth)), inBandWidth(zeroVal<ValueT>() + ValueT(inWidth));
347 Возвращает doLevelSetRebuild<GridType, util::NullInterrupter>( grid, isovalue, exBandWidth, inBandWidth, xform, nullptr)
```

<a id="sym-1872568"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetRebuild.h, строка 354 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::levelSetRebuild(const GridType & grid,float iso,float halfVal,const math::Transform * xform)
```

AST · строки 354–363

```
356 Операция — using ValueT = typename GridType::ValueType;
357 Объявляет — ValueT isovalue(zeroVal<ValueT>() + ValueT(iso)), halfWidth(zeroVal<ValueT>() + ValueT(halfVal));
361 Возвращает doLevelSetRebuild<GridType, util::NullInterrupter>( grid, isovalue, halfWidth, halfWidth, xform, nullptr)
```

<a id="sym-1872569"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 52 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetSphere(float radius,const openvdb::Vec3f & center,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupt=nullptr,bool threaded=true)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872581)

<a id="sym-1872570"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 71 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetSphere(float radius,const openvdb::Vec3f & center,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),bool threaded=true)
```

AST · строки 71–75

```
74 Возвращает createLevelSetSphere<GridType, util::NullInterrupter>(radius,center,voxelSize,halfWidth,nullptr,threaded)
```

<a id="sym-1872571"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::LevelSetSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 107 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::LevelSetSphere(ValueT radius,const Vec3T & center,InterruptT * interrupt=nullptr)
```

AST · строки 107–111

```
108 Инициализирует — : mRadius(radius), mCenter(center), mInterrupt(interrupt)
110 Если (mRadius<=0)
110   Вызывает OPENVDB_THROW(ValueError, "radius must be positive")
```

<a id="sym-1872572"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::getLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 118 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::getLevelSet(ValueT voxelSize,ValueT halfWidth,bool threaded=true)
```

AST · строки 118–124

```
120 Записывает в mGrid значение createLevelSet<GridT>(voxelSize, halfWidth)
121 Вызывает this->rasterSphere(voxelSize, halfWidth, threaded)
122 Вызывает mGrid->setGridClass(GRID_LEVEL_SET)
123 Возвращает mGrid
```

<a id="sym-1872573"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 127 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere(ValueT dx,ValueT w,bool threaded)
```

AST · строки 127–206

```
129 Если (!(dx>0.0f))
129   Вызывает OPENVDB_THROW(ValueError, "voxel size must be positive")
130 Если (!(w>1))
130   Вызывает OPENVDB_THROW(ValueError, "half-width must be larger than one")
133 Объявляет — const ValueT r0 = mRadius/dx, rmax = r0 + w;
136 Если (r0 < 1.5f)
136   Завершает вызов без значения
139 Объявляет — const Vec3T c(mCenter[0]/dx, mCenter[1]/dx, mCenter[2]/dx);
142 Объявляет — const int imin=math::Floor(c[0]-rmax), imax=math::Ceil(c[0]+rmax);
143 Объявляет — const int jmin=math::Floor(c[1]-rmax), jmax=math::Ceil(c[1]+rmax);
144 Объявляет — const int kmin=math::Floor(c[2]-rmax), kmax=math::Ceil(c[2]+rmax);
147 Объявляет — typename GridT::Accessor accessor = mGrid->getAccessor();
149 Если (mInterrupt)
149   Вызывает mInterrupt->start("Generating level set of sphere")
151 Объявляет — tbb::enumerable_thread_specific<TreeT> pool(mGrid->tree());
153 Объявляет — auto kernel = [&](const tbb::blocked_range<int>& r) { openvdb::Coord ijk; int &i = ijk[0], &j = ijk[1], &k = ijk[2], m=1; TreeT &tree = pool.local(); typename GridT::Accessor acc(tree); // Compute signed distances to sphere using leapfrogging in k for (i = r.begin(); i != r.end(); ++i) { if (util::wasInterrupted(mInterrupt)) return; const auto x2 = math::Pow2(ValueT(i) - c[0]); for (j = jmin; j <= jmax; ++j) { const auto x2y2 = math::Pow2(ValueT(j) - c[1]) + x2; for (k = kmin; k <= kmax; k += m) { m = 1; // Distance in voxel units to sphere const auto v = math::Sqrt(x2y2 + math::Pow2(ValueT(k)-c[2]))-r0; const auto d = math::Abs(v); if (d < w) { // inside narrow band acc.setValue(ijk, dx*v);// distance in world units } else { // outside narrow band m += math::Floor(d-w);// leapfrog } }//end leapfrog over k }//end loop over j }//end loop over i };
179 Если (threaded)
184   Вызывает tbb::parallel_for(tbb::blocked_range<int>(imin, imax, 128), kernel)
185   Операция — using RangeT = tbb::blocked_range<typename tbb::enumerable_thread_specific<TreeT>::iterator>;
186   Объявляет — struct Op { const bool mDelete; TreeT *mTree; Op(TreeT &tree) : mDelete(false), mTree(&tree) {} Op(const Op& other, tbb::split) : mDelete(true), mTree(new TreeT(other.mTree->background())) {} ~Op() { if (mDelete) delete mTree; } void operator()(const RangeT &r) { for (auto i=r.begin(); i!=r.end(); ++i) this->merge(*i);} void join(Op &other) { this->merge(*(other.mTree)); } void merge(TreeT &tree) { mTree->merge(tree, openvdb::MERGE_ACTIVE_STATES); } } op( mGrid->tree() );
196   Вызывает tbb::parallel_reduce(RangeT(pool.begin(), pool.end(), 4), op)
197 Иначе
198   Вызывает kernel(tbb::blocked_range<int>(imin, imax))
199   Вызывает mGrid->tree().merge(*pool.begin(), openvdb::MERGE_ACTIVE_STATES)
203 Вызывает tools::signedFloodFill(mGrid->tree(), threaded)
205 Если (mInterrupt)
205   Вызывает mInterrupt->end()
```

<a id="sym-1872574"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::__anon3b17a9530102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 153 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::__anon3b17a9530102(const tbb::blocked_range<int>& r)
```

Лямбда AST · строки 153–177

```
153 Захват лямбды — [&]
154 Объявляет — openvdb::Coord ijk;
155 Объявляет — int &i = ijk[0], &j = ijk[1], &k = ijk[2], m=1;
156 Объявляет — TreeT &tree = pool.local();
157 Объявляет — typename GridT::Accessor acc(tree);
159 Цикл — for (i = r.begin(); i != r.end(); ++i)
160   Если (util::wasInterrupted(mInterrupt))
160     Завершает вызов без значения
161   Объявляет — const auto x2 = math::Pow2(ValueT(i) - c[0]);
162   Цикл — for (j = jmin; j <= jmax; ++j)
163     Объявляет — const auto x2y2 = math::Pow2(ValueT(j) - c[1]) + x2;
164     Цикл — for (k = kmin; k <= kmax; k += m)
165       Записывает в m значение 1
167       Объявляет — const auto v = math::Sqrt(x2y2 + math::Pow2(ValueT(k)-c[2]))-r0;
168       Объявляет — const auto d = math::Abs(v);
169       Если (d < w)
170         Вызывает acc.setValue(ijk, dx*v)
171       Иначе
172         Обновляет m операцией += с math::Floor(d-w)
```

<a id="sym-1872575"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::Op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 189 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::Op(TreeT & tree)
```

AST · строки 189–189

```
189 Инициализирует — : mDelete(false), mTree(&tree)
189 Пустое тело функции.
```

<a id="sym-1872576"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::Op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 190 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::Op(const Op & other,tbb::split)
```

AST · строки 190–190

```
190 Инициализирует — : mDelete(true), mTree(new TreeT(other.mTree->background()))
190 Пустое тело функции.
```

<a id="sym-1872577"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::~Op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 191 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::~Op()
```

AST · строки 191–191

```
191 Если (mDelete)
191   Операция — delete mTree
```

<a id="sym-1872578"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 192 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::operator ()(const RangeT & r)
```

AST · строки 192–192

```
192 Цикл — for (auto i=r.begin(); i!=r.end(); ++i)
192   Вызывает this->merge(*i)
```

<a id="sym-1872579"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 193 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::join(Op & other)
```

AST · строки 193–193

```
193 Вызывает this->merge(*(other.mTree))
```

<a id="sym-1872580"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 194 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetSphere::rasterSphere::Op::merge(TreeT & tree)
```

Передаёт управление mTree->merge с аргументами tree, openvdb::MERGE_ACTIVE_STATES. Сам вызов записан как отдельная инструкция.

AST · строки 194–194

```
194 Вызывает mTree->merge(tree, openvdb::MERGE_ACTIVE_STATES)
```

<a id="sym-1872581"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetSphere.h, строка 220 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetSphere(float radius,const openvdb::Vec3f & center,float voxelSize,float halfWidth,InterruptT * interrupt,bool threaded)
```

AST · строки 220–230

```
224 Операция — static_assert(std::is_floating_point<typename GridType::ValueType>::value, "level set grids must have scalar, floating-point value types");
227 Операция — using ValueT = typename GridType::ValueType;
228 Объявляет — LevelSetSphere<GridType, InterruptT> factory(ValueT(radius), center, interrupt);
229 Возвращает factory.getLevelSet(ValueT(voxelSize), ValueT(halfWidth), threaded)
```

<a id="sym-1872582"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::State::State

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 75 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::State::State(math::BiasedGradientScheme s=math::HJWENO5_BIAS,math::TemporalIntegrationScheme t=math::TVD_RK1,int n=static_cast<int> (LEVEL_SET_HALF_WIDTH),int g=1)
```

AST · строки 75–78

```
78 Инициализирует — : spatialScheme(s), temporalScheme(t), normCount(n), grainSize(g)
78 Пустое тело функции.
```

<a id="sym-1872583"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::LevelSetTracker

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 87 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::LevelSetTracker(GridT & grid,InterruptT * interrupt=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872629)

Комментарий исходника

```
@brief Main constructor
@throw RuntimeError if the grid is not a level set
```

<a id="sym-1872584"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::~LevelSetTracker

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 89 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::~LevelSetTracker()
```

AST · строки 89–89

```
89 Операция — delete mLeafs
```

<a id="sym-1872585"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 94 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize(const MaskType * mask)
```

Комментарий исходника

```
@brief Iterative normalization, i.e. solving the Eikonal equation
@note The mask it optional and by default it is ignored.
```

<a id="sym-1872586"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 97 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize()
```

AST · строки 97–97

```
97 Вызывает this->normalize<MaskTreeType>(nullptr)
```

<a id="sym-1872587"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::track

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 101 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::track()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872631)

Комментарий исходника

```
@brief Track the level set interface, i.e. rebuild and normalize the
narrow band of the level set.
```

<a id="sym-1872588"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 107 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::prune()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872630)

Комментарий исходника

```
@brief Set voxels that are outside the narrow band to the background value
(if trimming is enabled) and prune the grid.
@details Pruning is done automatically as a step in tracking.
@sa @link setTrimming() setTrimming@endlink, @link trimming() trimming@endlink
```

<a id="sym-1872589"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::dilate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 124 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::dilate(int iterations=1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872632)

Комментарий исходника

```
@brief Fast but approximate dilation of the narrow band - one
layer at a time. Normally we recommend using the resize method below
which internally calls dilate (or erode) with the correct
number of @a iterations to achieve the desired half voxel width
of the narrow band (3 is recommended for most level set applications).

@note Since many level set applications perform
interface-tracking, which in turn rebuilds the narrow-band
accurately, this dilate method can often be used with a
single iterations of low-order re-normalization. This
effectively allows very narrow bands to be created from points
or polygons (e.g. with a half voxel width of 1), followed by a
fast but approximate dilation (typically with a half voxel
width of 3). This can be significantly faster than generating
the final width of the narrow band from points or polygons.
```

<a id="sym-1872590"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::erode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 128 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::erode(int iterations=1)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872633)

Комментарий исходника

```
@brief Erodes the width of the narrow-band and update the background values
@throw ValueError if @a iterations is larger than the current half-width.
```

<a id="sym-1872591"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::resize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 132 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::resize(Index halfWidth=static_cast<Index> (LEVEL_SET_HALF_WIDTH))
```

[Разбор связанной реализации](symbols-1873.md#sym-1872634)

Комментарий исходника

```
@brief Resize the width of the narrow band, i.e. perform
dilation and renormalization or erosion as required.
```

<a id="sym-1872592"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getHalfWidth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 135 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getHalfWidth() const
```

AST · строки 135–135

```
135 Возвращает mGrid->background()/mDx
```

<a id="sym-1872593"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 138 · function

```
State openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getState() const
```

AST · строки 138–138

```
138 Возвращает mState
```

<a id="sym-1872594"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 141 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setState(const State & s)
```

Выполняет присваивание mState из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в mState значение s
```

<a id="sym-1872595"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 144 · function

```
math::BiasedGradientScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getSpatialScheme() const
```

AST · строки 144–144

```
144 Возвращает mState.spatialScheme
```

<a id="sym-1872596"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setSpatialScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 147 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setSpatialScheme(math::BiasedGradientScheme s)
```

Выполняет присваивание mState.spatialScheme из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в mState.spatialScheme значение s
```

<a id="sym-1872597"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 150 · function

```
math::TemporalIntegrationScheme openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getTemporalScheme() const
```

AST · строки 150–150

```
150 Возвращает mState.temporalScheme
```

<a id="sym-1872598"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setTemporalScheme

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 153 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setTemporalScheme(math::TemporalIntegrationScheme s)
```

Выполняет присваивание mState.temporalScheme из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в mState.temporalScheme значение s
```

<a id="sym-1872599"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getNormCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 157 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getNormCount() const
```

AST · строки 157–157

```
157 Возвращает mState.normCount
```

<a id="sym-1872600"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setNormCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 161 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setNormCount(int n)
```

Выполняет присваивание mState.normCount из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в mState.normCount значение n
```

<a id="sym-1872601"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 164 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::getGrainSize() const
```

AST · строки 164–164

```
164 Возвращает mState.grainSize
```

<a id="sym-1872602"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 168 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setGrainSize(int grainsize)
```

Выполняет присваивание mState.grainSize из grainsize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–168

```
168 Записывает в mState.grainSize значение grainsize
```

<a id="sym-1872603"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::trimming

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 173 · function

```
TrimMode openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::trimming() const
```

AST · строки 173–173

```
173 Возвращает mTrimMode
```

<a id="sym-1872604"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setTrimming

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 176 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::setTrimming(TrimMode mode)
```

Выполняет присваивание mTrimMode из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в mTrimMode значение mode
```

<a id="sym-1872605"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 178 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::voxelSize() const
```

AST · строки 178–178

```
178 Возвращает mDx
```

<a id="sym-1872606"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::startInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 180 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::startInterrupter(const char * msg)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872635)

<a id="sym-1872607"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::endInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 182 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::endInterrupter()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872636)

<a id="sym-1872608"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::checkInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 185 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::checkInterrupter()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872637)

Комментарий исходника

```
@return false if the process was interrupted
```

<a id="sym-1872609"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 187 · function

```
const GridType & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::grid() const
```

Границы Ctags · строки 187–187

```
187 Возвращает *mGrid
```

<a id="sym-1872610"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::leafs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 189 · function

```
LeafManagerType & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::leafs()
```

Границы Ctags · строки 189–189

```
189 Возвращает *mLeafs
```

<a id="sym-1872611"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::leafs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 191 · function

```
const LeafManagerType & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::leafs() const
```

Границы Ctags · строки 191–191

```
191 Возвращает *mLeafs
```

<a id="sym-1872612"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::LevelSetTracker

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 195 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::LevelSetTracker(const LevelSetTracker &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1872613"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 196 · prototype

```
LevelSetTracker & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::operator =(const LevelSetTracker &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1872614"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::Trim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 203 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::Trim(LevelSetTracker & tracker)
```

AST · строки 203–203

```
203 Инициализирует — : mTracker(tracker)
203 Пустое тело функции.
```

<a id="sym-1872615"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::trim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 204 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::trim()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872641)

<a id="sym-1872616"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 205 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::operator ()(const LeafRange & r) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872642)

<a id="sym-1872617"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::Normalizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 221 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::Normalizer(LevelSetTracker & tracker,const MaskT * mask)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872643)

<a id="sym-1872618"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 222 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::normalize()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872644)

<a id="sym-1872619"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 223 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::operator ()(const LeafRange & r) const
```

AST · строки 223–223

```
223 Вызывает mTask(const_cast<Normalizer*>(this), r)
```

<a id="sym-1872620"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 224 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::cook(const char * msg,int swapBuffer=0)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872645)

<a id="sym-1872621"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 226 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler(const LeafRange & range,Index phiBuffer,Index resultBuffer)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872647)

<a id="sym-1872622"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 227 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler01(const LeafRange & r)
```

AST · строки 227–227

```
227 Вызывает this->euler<0,1>(r, 0, 1)
```

<a id="sym-1872623"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler12

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 228 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler12(const LeafRange & r)
```

AST · строки 228–228

```
228 Вызывает this->euler<1,2>(r, 1, 1)
```

<a id="sym-1872624"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler34

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 229 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler34(const LeafRange & r)
```

AST · строки 229–229

```
229 Вызывает this->euler<3,4>(r, 1, 2)
```

<a id="sym-1872625"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler13

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 230 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler13(const LeafRange & r)
```

AST · строки 230–230

```
230 Вызывает this->euler<1,3>(r, 1, 2)
```

<a id="sym-1872626"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 232 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::eval(StencilT & stencil,const ValueType * phi,ValueType * result,Index n) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872646)

<a id="sym-1872627"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 240 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize1(const MaskT * mask)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872639)

<a id="sym-1872628"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 244 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize2(const MaskT * mask)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872640)

<a id="sym-1872629"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::LevelSetTracker

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 260 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::LevelSetTracker(GridT & grid,InterruptT * interrupt)
```

AST · строки 260–277

```
260 Инициализирует — : mGrid(&grid), mLeafs(new LeafManagerType(grid.tree())), mInterrupter(interrupt), mDx(static_cast<ValueType>(grid.voxelSize()[0])), mState()
267 Если ( !grid.hasUniformVoxels() )
268   Вызывает OPENVDB_THROW(RuntimeError, "The transform must have uniform scale for the LevelSetTracker to function")
271 Если ( grid.getGridClass() != GRID_LEVEL_SET)
272   Вызывает OPENVDB_THROW(RuntimeError, "LevelSetTracker expected a level set, got a grid of class \"" + grid.gridClassToString(grid.getGridClass()) + "\" [hint: Grid::setGridClass(openvdb::GRID_LEVEL_SET)]")
```

<a id="sym-1872630"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 282 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::prune()
```

AST · строки 282–300

```
284 Вызывает this->startInterrupter("Pruning Level Set")
287 Выбор ветви — switch (mTrimMode)
288   Ветка TrimMode::kNone
288     Выходит из ближайшего цикла или switch — break;
289   Ветка TrimMode::kInterior
289     Вызывает Trim<TrimMode::kInterior>(*this).trim()
289     Выходит из ближайшего цикла или switch — break;
290   Ветка TrimMode::kExterior
290     Вызывает Trim<TrimMode::kExterior>(*this).trim()
290     Выходит из ближайшего цикла или switch — break;
291   Ветка TrimMode::kAll
291     Вызывает Trim<TrimMode::kAll>(*this).trim()
291     Выходит из ближайшего цикла или switch — break;
295 Вызывает tools::pruneLevelSet(mGrid->tree())
298 Вызывает mLeafs->rebuildLeafArray()
299 Вызывает this->endInterrupter()
```

<a id="sym-1872631"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::track

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 305 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::track()
```

AST · строки 305–315

```
308 Вызывает tools::dilateActiveValues( *mLeafs, 1, tools::NN_FACE, tools::IGNORE_TILES)
311 Вызывает this->normalize()
314 Вызывает this->prune()
```

<a id="sym-1872632"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::dilate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 320 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::dilate(int iterations)
```

AST · строки 320–337

```
322 Если (this->getNormCount() == 0)
323   Цикл — for (int i=0; i < iterations; ++i)
324     Вызывает tools::dilateActiveValues( *mLeafs, 1, tools::NN_FACE, tools::IGNORE_TILES)
325     Вызывает tools::changeLevelSetBackground(this->leafs(), mDx + mGrid->background())
327 Иначе
328   Цикл — for (int i=0; i < iterations; ++i)
329     Объявляет — MaskTreeType mask0(mGrid->tree(), false, TopologyCopy());
330     Вызывает tools::dilateActiveValues( *mLeafs, 1, tools::NN_FACE, tools::IGNORE_TILES)
331     Вызывает tools::changeLevelSetBackground(this->leafs(), mDx + mGrid->background())
332     Объявляет — MaskTreeType mask(mGrid->tree(), false, TopologyCopy());
333     Вызывает mask.topologyDifference(mask0)
334     Вызывает this->normalize(&mask)
```

<a id="sym-1872633"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::erode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 342 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::erode(int iterations)
```

AST · строки 342–349

```
344 Вызывает tools::erodeActiveValues(*mLeafs, iterations, tools::NN_FACE, tools::IGNORE_TILES)
345 Вызывает tools::pruneLevelSet(mLeafs->tree())
346 Вызывает mLeafs->rebuildLeafArray()
347 Объявляет — const ValueType background = mGrid->background() - ValueType(iterations) * mDx;
348 Вызывает tools::changeLevelSetBackground(this->leafs(), background)
```

<a id="sym-1872634"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::resize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 354 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::resize(Index halfWidth)
```

AST · строки 354–364

```
356 Объявляет — const int wOld = static_cast<int>(math::RoundDown(this->getHalfWidth()));
357 Объявляет — const int wNew = static_cast<int>(halfWidth);
358 Если (wOld < wNew)
359   Вызывает this->dilate(wNew - wOld)
360 Иначе
360   Если (wOld > wNew)
361     Вызывает this->erode(wOld - wNew)
363 Возвращает wOld != wNew
```

<a id="sym-1872635"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::startInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 369 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::startInterrupter(const char * msg)
```

AST · строки 369–372

```
371 Если (mInterrupter)
371   Вызывает mInterrupter->start(msg)
```

<a id="sym-1872636"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::endInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 377 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::endInterrupter()
```

AST · строки 377–380

```
379 Если (mInterrupter)
379   Вызывает mInterrupter->end()
```

<a id="sym-1872637"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::checkInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 385 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::checkInterrupter()
```

AST · строки 385–392

```
387 Если (util::wasInterrupted(mInterrupter))
388   Вызывает thread::cancelGroupExecution()
389   Возвращает false
391 Возвращает true
```

<a id="sym-1872638"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 398 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize(const MaskT * mask)
```

AST · строки 398–415

```
400 Выбор ветви — switch (this->getSpatialScheme())
401   Ветка math::FIRST_BIAS
402     Вызывает this->normalize1<math::FIRST_BIAS , MaskT>(mask)
402     Выходит из ближайшего цикла или switch — break;
403   Ветка math::SECOND_BIAS
404     Вызывает this->normalize1<math::SECOND_BIAS, MaskT>(mask)
404     Выходит из ближайшего цикла или switch — break;
405   Ветка math::THIRD_BIAS
406     Вызывает this->normalize1<math::THIRD_BIAS, MaskT>(mask)
406     Выходит из ближайшего цикла или switch — break;
407   Ветка math::WENO5_BIAS
408     Вызывает this->normalize1<math::WENO5_BIAS, MaskT>(mask)
408     Выходит из ближайшего цикла или switch — break;
409   Ветка math::HJWENO5_BIAS
410     Вызывает this->normalize1<math::HJWENO5_BIAS, MaskT>(mask)
410     Выходит из ближайшего цикла или switch — break;
411   Ветка math::UNKNOWN_BIAS
412   Ветка default
413     Вызывает OPENVDB_THROW(ValueError, "Spatial difference scheme not supported!")
```

<a id="sym-1872639"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 421 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize1(const MaskT * mask)
```

AST · строки 421–434

```
423 Выбор ветви — switch (this->getTemporalScheme())
424   Ветка math::TVD_RK1
425     Вызывает this->normalize2<SpatialScheme, math::TVD_RK1, MaskT>(mask)
425     Выходит из ближайшего цикла или switch — break;
426   Ветка math::TVD_RK2
427     Вызывает this->normalize2<SpatialScheme, math::TVD_RK2, MaskT>(mask)
427     Выходит из ближайшего цикла или switch — break;
428   Ветка math::TVD_RK3
429     Вызывает this->normalize2<SpatialScheme, math::TVD_RK3, MaskT>(mask)
429     Выходит из ближайшего цикла или switch — break;
430   Ветка math::UNKNOWN_TIS
431   Ветка default
432     Вызывает OPENVDB_THROW(ValueError, "Temporal integration scheme not supported!")
```

<a id="sym-1872640"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 442 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::normalize2(const MaskT * mask)
```

AST · строки 442–446

```
444 Объявляет — Normalizer<SpatialScheme, TemporalScheme, MaskT> tmp(*this, mask);
445 Вызывает tmp.normalize()
```

<a id="sym-1872641"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::trim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 455 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::trim()
```

Границы Ctags с фрагментами · строки 455–469

```
457 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (Trimming != TrimMode::kNone)
459 Объявляет — const int grainSize = mTracker.getGrainSize();
460 Объявляет — const LeafRange range = mTracker.leafs().leafRange(grainSize);
462 Если (grainSize>0)
463   Вызывает tbb::parallel_for(range, *this)
464 Иначе
465   Вызывает (*this)(range)
468 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1872642"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 476 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Trim::operator ()(const LeafRange & range) const
```

Границы Ctags с фрагментами · строки 476–506

```
478 Вызывает mTracker.checkInterrupter()
479 Объявляет — const ValueType gamma = mTracker.mGrid->background();
481 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN for (auto leafIter = range.begin();
482 Операция — leafIter
482 Фрагмент с неоднозначным синтаксисом — ++leafIter)
483 Объявляет — auto& leaf = *leafIter;
484 Цикл — for (auto iter = leaf.beginValueOn(); iter; ++iter)
485   Объявляет — const auto val = *iter;
486   Выбор ветви — switch (Trimming)
487     Ветка TrimMode::kNone
488       Выходит из ближайшего цикла или switch — break;
489     Ветка TrimMode::kInterior
490       Если (val <= -gamma)
490         Вызывает leaf.setValueOff(iter.pos(), -gamma)
491       Выходит из ближайшего цикла или switch — break;
492     Ветка TrimMode::kExterior
493       Если (val >= gamma)
493         Вызывает leaf.setValueOff(iter.pos(), gamma)
494       Выходит из ближайшего цикла или switch — break;
495     Ветка TrimMode::kAll
496       Если (val <= -gamma)
497         Вызывает leaf.setValueOff(iter.pos(), -gamma)
498       Иначе
498         Если (val >= gamma)
499           Вызывает leaf.setValueOff(iter.pos(), gamma)
501       Выходит из ближайшего цикла или switch — break;
505 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1872643"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::Normalizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 518 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::Normalizer(LevelSetTracker & tracker,const MaskT * mask)
```

AST · строки 518–526

```
519 Инициализирует — : mTracker(tracker) , mMask(mask) , mDt(tracker.voxelSize()*(TemporalScheme == math::TVD_RK1 ? 0.3f : TemporalScheme == math::TVD_RK2 ? 0.9f : 1.0f)) , mInvDx(1.0f/tracker.voxelSize()) , mTask(nullptr)
525 Пустое тело функции.
```

<a id="sym-1872644"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 535 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::normalize()
```

AST с фрагментами · строки 535–598

```
537 Операция — namespace ph = std::placeholders;
540 Вызывает mTracker.mLeafs->rebuildAuxBuffers(TemporalScheme == math::TVD_RK3 ? 2 : 1)
542 Цикл — for (int n=0, e=mTracker.getNormCount(); n < e; ++n)
544   Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
595   Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
597 Вызывает mTracker.mLeafs->removeAuxBuffers()
```

<a id="sym-1872645"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 609 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::cook(const char * msg,int swapBuffer)
```

AST · строки 609–621

```
611 Вызывает mTracker.startInterrupter( msg )
613 Объявляет — const int grainSize = mTracker.getGrainSize();
614 Объявляет — const LeafRange range = mTracker.leafs().leafRange(grainSize);
616 Операция — grainSize>0 ? tbb::parallel_for(range, *this) : (*this)(range)
618 Вызывает mTracker.leafs().swapLeafBuffer(swapBuffer, grainSize==0)
620 Вызывает mTracker.endInterrupter()
```

<a id="sym-1872646"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 631 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::eval(StencilT & stencil,const ValueType * phi,ValueType * result,Index n) const
```

AST · строки 631–643

```
633 Операция — using GradientT = typename math::ISGradientNormSqrd<SpatialScheme>;
634 Объявляет — static const ValueType alpha = ValueType(Nominator)/ValueType(Denominator);
635 Объявляет — static const ValueType beta = ValueType(1) - alpha;
637 Объявляет — const ValueType normSqGradPhi = GradientT::result(stencil);
638 Объявляет — const ValueType phi0 = stencil.getValue();
639 Объявляет — ValueType v = phi0 / ( math::Sqrt(math::Pow2(phi0) + normSqGradPhi) + math::Tolerance<ValueType>::value() );
641 Записывает в v значение phi0 - mDt * v * (math::Sqrt(normSqGradPhi) * mInvDx - 1.0f)
642 Записывает в result[n] значение Nominator ? alpha * phi[n] + beta * v : v
```

<a id="sym-1872647"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTracker.h, строка 653 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetTracker::Normalizer::euler(const LeafRange & range,Index phiBuffer,Index resultBuffer)
```

AST · строки 653–676

```
655 Вызывает mTracker.checkInterrupter()
657 Объявляет — StencilT stencil(mTracker.grid());
659 Цикл — for (typename LeafRange::Iterator leafIter = range.begin(); leafIter; ++leafIter)
660   Объявляет — const ValueType* phi = leafIter.buffer(phiBuffer).data();
661   Объявляет — ValueType* result = leafIter.buffer(resultBuffer).data();
662   Если (mMask == nullptr)
663     Цикл — for (auto iter = leafIter->cbeginValueOn(); iter; ++iter)
664       Вызывает stencil.moveTo(iter)
665       Вызывает this->eval<Nominator, Denominator>(stencil, phi, result, iter.pos())
667   Иначе
667     Если (const MaskLeafT* mask = mMask->probeLeaf(leafIter->origin()))
668       Объявляет — const ValueType* phi0 = leafIter->buffer().data();
669       Цикл — for (MaskIterT iter = mask->cbeginValueOn(); iter; ++iter)
670         Объявляет — const Index i = iter.pos();
671         Вызывает stencil.moveTo(iter.getCoord(), phi0[i])
672         Вызывает this->eval<Nominator, Denominator>(stencil, phi, result, i)
```

<a id="sym-1872648"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTubes.h, строка 46 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupter=nullptr,bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874547)

<a id="sym-1872649"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTubes.h, строка 65 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874548)

<a id="sym-1872650"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTubes.h, строка 88 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius1,ScalarType radius2,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupter=nullptr,bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874549)

<a id="sym-1872651"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTubes.h, строка 110 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTaperedCapsule(const math::Vec3<ScalarType> & pt1,const math::Vec3<ScalarType> & pt2,ScalarType radius1,ScalarType radius2,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874550)

<a id="sym-1872652"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTubes.h, строка 147 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec2I> & segments,ScalarType radius,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),InterruptT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874545)

<a id="sym-1872653"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetTubes.h, строка 169 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetTubeComplex(const std::vector<math::Vec3<ScalarType>> & vertices,const std::vector<Vec2I> & segments,const std::vector<ScalarType> & radii,float voxelSize,float halfWidth=float (LEVEL_SET_HALF_WIDTH),TubeRadiiPolicy radii_policy=TUBE_AUTOMATIC,InterruptT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874546)

<a id="sym-1872654"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::__anon22dc146a0111::lsutilGridMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 45 · function

```
GridType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::__anon22dc146a0111::lsutilGridMax()
```

AST · строки 45–48

```
47 Возвращает std::numeric_limits<typename GridType::ValueType>::max()
```

<a id="sym-1872655"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::__anon22dc146a0111::lsutilGridZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 51 · function

```
GridType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::__anon22dc146a0111::lsutilGridZero()
```

AST · строки 51–54

```
53 Возвращает zeroVal<typename GridType::ValueType>()
```

<a id="sym-1872656"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 78 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::sdfToFogVolume(GridType & grid,typename GridType::ValueType cutoffDistance=lsutilGridMax<GridType> ())
```

[Разбор связанной реализации](symbols-1873.md#sym-1872743)

<a id="sym-1872657"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfInteriorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 95 · prototype

```
GridOrTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::sdfInteriorMask(const GridOrTreeType & volume,typename GridOrTreeType::ValueType isovalue=lsutilGridZero<GridOrTreeType> ())
```

[Разбор связанной реализации](symbols-1873.md#sym-1872744)

<a id="sym-1872658"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractEnclosedRegion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 122 · prototype

```
GridOrTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractEnclosedRegion(const GridOrTreeType & volume,typename GridOrTreeType::ValueType isovalue=lsutilGridZero<GridOrTreeType> (),const typename TreeAdapter<GridOrTreeType>::TreeType::template ValueConverter<bool>::Type * fillMask=nullptr)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872745)

<a id="sym-1872659"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractIsosurfaceMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 136 · prototype

```
GridOrTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractIsosurfaceMask(const GridOrTreeType & volume,typename GridOrTreeType::ValueType isovalue)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872746)

<a id="sym-1872660"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractActiveVoxelSegmentMasks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 146 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::extractActiveVoxelSegmentMasks(const GridOrTreeType & volume,std::vector<typename GridOrTreeType::template ValueConverter<bool>::Type::Ptr> & masks)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872747)

<a id="sym-1872661"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::segmentActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 159 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::segmentActiveVoxels(const GridOrTreeType & volume,std::vector<typename GridOrTreeType::Ptr> & segments)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872748)

<a id="sym-1872662"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::segmentSDF

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 173 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::segmentSDF(const GridOrTreeType & volume,std::vector<typename GridOrTreeType::Ptr> & segments)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872749)

<a id="sym-1872663"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorVoxels::MaskInteriorVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 192 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorVoxels::MaskInteriorVoxels(ValueType isovalue,const LeafNodeType ** nodes,BoolLeafNodeType ** maskNodes)
```

AST · строки 192–196

```
194 Инициализирует — : mNodes(nodes), mMaskNodes(maskNodes), mIsovalue(isovalue)
195 Пустое тело функции.
```

<a id="sym-1872664"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 198 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorVoxels::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 198–225

```
200 Объявляет — BoolLeafNodeType * maskNodePt = nullptr;
202 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
204   Записывает в mMaskNodes[n] значение nullptr
205   Объявляет — const LeafNodeType& node = *mNodes[n];
207   Если (!maskNodePt)
208     Записывает в maskNodePt значение new BoolLeafNodeType(node.origin(), false)
209   Иначе
210     Вызывает maskNodePt->setOrigin(node.origin())
213   Объявляет — const ValueType* values = &node.getValue(0);
214   Цикл — for (Index i = 0; i < LeafNodeType::SIZE; ++i)
215     Если (values[i] < mIsovalue)
215       Вызывает maskNodePt->setValueOn(i, true)
218   Если (maskNodePt->onVoxelCount() > 0)
219     Записывает в mMaskNodes[n] значение maskNodePt
220     Записывает в maskNodePt значение nullptr
224 Операция — delete maskNodePt
```

<a id="sym-1872665"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorTiles::MaskInteriorTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 238 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorTiles::MaskInteriorTiles(ValueType isovalue,const TreeType & tree,InternalNodeType ** maskNodes)
```

AST · строки 238–239

```
239 Инициализирует — : mTree(&tree), mMaskNodes(maskNodes), mIsovalue(isovalue)
239 Пустое тело функции.
```

<a id="sym-1872666"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorTiles::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 241 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskInteriorTiles::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 241–252

```
242 Объявляет — tree::ValueAccessor<const TreeType> acc(*mTree);
243 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
244   Объявляет — typename InternalNodeType::ValueAllIter it = mMaskNodes[n]->beginValueAll();
245   Цикл — for (; it; ++it)
246     Если (acc.getValue(it.getCoord()) < mIsovalue)
247       Вызывает it.setValue(true)
248       Вызывает it.setValueOn(true)
```

<a id="sym-1872667"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::PopulateTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 266 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::PopulateTree(TreeType & tree,LeafNodeType ** leafnodes,const size_t * nodexIndexMap,ValueType background)
```

AST · строки 266–273

```
268 Инициализирует — : mNewTree(background) , mTreePt(&tree) , mNodes(leafnodes) , mNodeIndexMap(nodexIndexMap)
272 Пустое тело функции.
```

<a id="sym-1872668"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::PopulateTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 275 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::PopulateTree(PopulateTree & rhs,tbb::split)
```

AST · строки 275–281

```
276 Инициализирует — : mNewTree(rhs.mNewTree.background()) , mTreePt(&mNewTree) , mNodes(rhs.mNodes) , mNodeIndexMap(rhs.mNodeIndexMap)
280 Пустое тело функции.
```

<a id="sym-1872669"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 283 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 283–298

```
285 Объявляет — tree::ValueAccessor<TreeType> acc(*mTreePt);
287 Если (mNodeIndexMap)
288   Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
289     Цикл — for (size_t i = mNodeIndexMap[n], I = mNodeIndexMap[n + 1]; i < I; ++i)
290       Если (mNodes[i] != nullptr)
290         Вызывает acc.addLeaf(mNodes[i])
293 Иначе
294   Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
295     Вызывает acc.addLeaf(mNodes[n])
```

<a id="sym-1872670"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 300 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::PopulateTree::join(PopulateTree & rhs)
```

Передаёт управление mTreePt->merge с аргументами *rhs.mTreePt. Сам вызов записан как отдельная инструкция.

AST · строки 300–300

```
300 Вызывает mTreePt->merge(*rhs.mTreePt)
```

<a id="sym-1872671"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::LabelBoundaryVoxels::LabelBoundaryVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 317 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::LabelBoundaryVoxels::LabelBoundaryVoxels(ValueType isovalue,const LeafNodeType ** nodes,CharLeafNodeType ** maskNodes)
```

AST · строки 317–321

```
319 Инициализирует — : mNodes(nodes), mMaskNodes(maskNodes), mIsovalue(isovalue)
320 Пустое тело функции.
```

<a id="sym-1872672"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::LabelBoundaryVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 323 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::LabelBoundaryVoxels::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 323–350

```
325 Объявляет — CharLeafNodeType * maskNodePt = nullptr;
327 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
329   Записывает в mMaskNodes[n] значение nullptr
330   Объявляет — const LeafNodeType& node = *mNodes[n];
332   Если (!maskNodePt)
333     Записывает в maskNodePt значение new CharLeafNodeType(node.origin(), 1)
334   Иначе
335     Вызывает maskNodePt->setOrigin(node.origin())
338   Объявляет — typename LeafNodeType::ValueOnCIter it;
339   Цикл — for (it = node.cbeginValueOn(); it; ++it)
340     Вызывает maskNodePt->setValueOn(it.pos(), ((*it - mIsovalue) < 0.0) ? 0 : 1)
343   Если (maskNodePt->onVoxelCount() > 0)
344     Записывает в mMaskNodes[n] значение maskNodePt
345     Записывает в maskNodePt значение nullptr
349 Операция — delete maskNodePt
```

<a id="sym-1872673"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FlipRegionSign::FlipRegionSign

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 362 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FlipRegionSign::FlipRegionSign(LeafNodeType ** nodes)
```

AST · строки 362–362

```
362 Инициализирует — : mNodes(nodes)
362 Пустое тело функции.
```

<a id="sym-1872674"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FlipRegionSign::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 364 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FlipRegionSign::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 364–371

```
365 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
366   Объявляет — ValueType* values = const_cast<ValueType*>(&mNodes[n]->getValue(0));
367   Цикл — for (Index i = 0; i < LeafNodeType::SIZE; ++i)
368     Записывает в values[i] значение values[i] < 0 ? 1 : -1
```

<a id="sym-1872675"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::FindMinVoxelValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 382 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::FindMinVoxelValue(LeafNodeType const * const * const leafnodes)
```

AST · строки 382–386

```
383 Инициализирует — : minValue(std::numeric_limits<ValueType>::max()) , mNodes(leafnodes)
385 Пустое тело функции.
```

<a id="sym-1872676"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::FindMinVoxelValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 388 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::FindMinVoxelValue(FindMinVoxelValue & rhs,tbb::split)
```

AST · строки 388–392

```
389 Инициализирует — : minValue(std::numeric_limits<ValueType>::max()) , mNodes(rhs.mNodes)
391 Пустое тело функции.
```

<a id="sym-1872677"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 394 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 394–401

```
395 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
396   Объявляет — const ValueType* data = mNodes[n]->buffer().data();
397   Цикл — for (Index i = 0; i < LeafNodeType::SIZE; ++i)
398     Записывает в minValue значение std::min(minValue, data[i])
```

<a id="sym-1872678"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 403 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinVoxelValue::join(FindMinVoxelValue & rhs)
```

AST · строки 403–403

```
403 Записывает в minValue значение std::min(minValue, rhs.minValue)
```

<a id="sym-1872679"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::FindMinTileValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 416 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::FindMinTileValue(InternalNodeType const * const * const nodes)
```

AST · строки 416–420

```
417 Инициализирует — : minValue(std::numeric_limits<ValueType>::max()) , mNodes(nodes)
419 Пустое тело функции.
```

<a id="sym-1872680"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::FindMinTileValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 422 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::FindMinTileValue(FindMinTileValue & rhs,tbb::split)
```

AST · строки 422–426

```
423 Инициализирует — : minValue(std::numeric_limits<ValueType>::max()) , mNodes(rhs.mNodes)
425 Пустое тело функции.
```

<a id="sym-1872681"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 428 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 428–435

```
429 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
430   Объявляет — typename InternalNodeType::ValueAllCIter it = mNodes[n]->beginValueAll();
431   Цикл — for (; it; ++it)
432     Записывает в minValue значение std::min(minValue, *it)
```

<a id="sym-1872682"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 437 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FindMinTileValue::join(FindMinTileValue & rhs)
```

AST · строки 437–437

```
437 Записывает в minValue значение std::min(minValue, rhs.minValue)
```

<a id="sym-1872683"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFVoxelsToFogVolume::SDFVoxelsToFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 450 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFVoxelsToFogVolume::SDFVoxelsToFogVolume(LeafNodeType ** nodes,ValueType cutoffDistance)
```

AST · строки 450–453

```
451 Инициализирует — : mNodes(nodes), mWeight(ValueType(1.0) / cutoffDistance)
452 Пустое тело функции.
```

<a id="sym-1872684"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFVoxelsToFogVolume::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 455 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFVoxelsToFogVolume::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 455–473

```
457 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
459   Объявляет — LeafNodeType& node = *mNodes[n];
460   Вызывает node.setValuesOff()
462   Объявляет — ValueType* values = node.buffer().data();
463   Цикл — for (Index i = 0; i < LeafNodeType::SIZE; ++i)
464     Записывает в values[i] значение values[i] > ValueType(0.0) ? ValueType(0.0) : values[i] * mWeight
465     Если (values[i] > ValueType(0.0))
465       Вызывает node.setValueOn(i)
468   Если (node.onVoxelCount() == 0)
469     Операция — delete mNodes[n]
470     Записывает в mNodes[n] значение nullptr
```

<a id="sym-1872685"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFTilesToFogVolume::SDFTilesToFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 483 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFTilesToFogVolume::SDFTilesToFogVolume(const TreeType & tree,InternalNodeType ** nodes)
```

AST · строки 483–484

```
484 Инициализирует — : mTree(&tree), mNodes(nodes)
484 Пустое тело функции.
```

<a id="sym-1872686"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFTilesToFogVolume::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 486 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SDFTilesToFogVolume::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 486–500

```
488 Операция — using ValueType = typename TreeType::ValueType;
489 Объявляет — tree::ValueAccessor<const TreeType> acc(*mTree);
491 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
492   Объявляет — typename InternalNodeType::ValueAllIter it = mNodes[n]->beginValueAll();
493   Цикл — for (; it; ++it)
494     Если (acc.getValue(it.getCoord()) < ValueType(0.0))
495       Вызывает it.setValue(ValueType(1.0))
496       Вызывает it.setValueOn(true)
```

<a id="sym-1872687"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::FillMaskBoundary

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 515 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::FillMaskBoundary(const TreeType & tree,ValueType isovalue,const BoolTreeType & fillMask,const BoolLeafNodeType ** fillNodes,BoolLeafNodeType ** newNodes)
```

AST · строки 515–523

```
517 Инициализирует — : mTree(&tree) , mFillMask(&fillMask) , mFillNodes(fillNodes) , mNewNodes(newNodes) , mIsovalue(isovalue)
522 Пустое тело функции.
```

<a id="sym-1872688"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 525 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 525–613

```
527 Объявляет — tree::ValueAccessor<const BoolTreeType> maskAcc(*mFillMask);
528 Объявляет — tree::ValueAccessor<const TreeType> distAcc(*mTree);
530 Объявляет — std::unique_ptr<char[]> valueMask(new char[BoolLeafNodeType::SIZE]);
532 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
534   Записывает в mNewNodes[n] значение nullptr
535   Объявляет — const BoolLeafNodeType& node = *mFillNodes[n];
536   Объявляет — const Coord& origin = node.origin();
538   Объявляет — const bool denseNode = node.isDense();
541   Если (denseNode)
543     Объявляет — int denseNeighbors = 0;
545     Объявляет — const BoolLeafNodeType* neighborNode = maskAcc.probeConstLeaf(origin.offsetBy(-1, 0, 0));
547     Если (neighborNode && neighborNode->isDense())
547       Операция — ++denseNeighbors
549     Записывает в neighborNode значение maskAcc.probeConstLeaf(origin.offsetBy(BoolLeafNodeType::DIM, 0, 0))
550     Если (neighborNode && neighborNode->isDense())
550       Операция — ++denseNeighbors
552     Записывает в neighborNode значение maskAcc.probeConstLeaf(origin.offsetBy(0, -1, 0))
553     Если (neighborNode && neighborNode->isDense())
553       Операция — ++denseNeighbors
555     Записывает в neighborNode значение maskAcc.probeConstLeaf(origin.offsetBy(0, BoolLeafNodeType::DIM, 0))
556     Если (neighborNode && neighborNode->isDense())
556       Операция — ++denseNeighbors
558     Записывает в neighborNode значение maskAcc.probeConstLeaf(origin.offsetBy(0, 0, -1))
559     Если (neighborNode && neighborNode->isDense())
559       Операция — ++denseNeighbors
561     Записывает в neighborNode значение maskAcc.probeConstLeaf(origin.offsetBy(0, 0, BoolLeafNodeType::DIM))
562     Если (neighborNode && neighborNode->isDense())
562       Операция — ++denseNeighbors
564     Если (denseNeighbors == 6)
564       Переходит к следующей итерации — continue;
568   Вызывает memset(valueMask.get(), 0, sizeof(char) * BoolLeafNodeType::SIZE)
570   Объявляет — const typename TreeType::LeafNodeType* distNode = distAcc.probeConstLeaf(origin);
574   Объявляет — bool earlyTermination = false;
576   Если (!denseNode)
577     Если (distNode)
578       Вызывает evalInternalNeighborsP(valueMask.get(), node, *distNode)
579       Вызывает evalInternalNeighborsN(valueMask.get(), node, *distNode)
580     Иначе
580       Если (distAcc.getValue(origin) > mIsovalue)
581         Записывает в earlyTermination значение evalInternalNeighborsP(valueMask.get(), node)
582         Если (!earlyTermination)
583           Записывает в earlyTermination значение evalInternalNeighborsN(valueMask.get(), node)
590   Если (!earlyTermination)
591     Вызывает evalExternalNeighborsX<true>(valueMask.get(), node, maskAcc, distAcc)
592     Вызывает evalExternalNeighborsX<false>(valueMask.get(), node, maskAcc, distAcc)
593     Вызывает evalExternalNeighborsY<true>(valueMask.get(), node, maskAcc, distAcc)
594     Вызывает evalExternalNeighborsY<false>(valueMask.get(), node, maskAcc, distAcc)
595     Вызывает evalExternalNeighborsZ<true>(valueMask.get(), node, maskAcc, distAcc)
596     Вызывает evalExternalNeighborsZ<false>(valueMask.get(), node, maskAcc, distAcc)
601   Объявляет — int numBoundaryValues = 0;
602   Цикл — for (Index i = 0, I = BoolLeafNodeType::SIZE; i < I; ++i)
603     Обновляет numBoundaryValues операцией += с valueMask[i] == 1
606   Если (numBoundaryValues > 0)
607     Записывает в mNewNodes[n] значение new BoolLeafNodeType(origin, false)
608     Цикл — for (Index i = 0, I = BoolLeafNodeType::SIZE; i < I; ++i)
609       Если (valueMask[i] == 1)
609         Вызывает mNewNodes[n]->setValueOn(i)
```

<a id="sym-1872689"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsP

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 617 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsP(char * valueMask,const BoolLeafNodeType & node,const LeafNodeType & distNode) const
```

AST · строки 617–671

```
620 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
621   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
622   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
623     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
624     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM - 1; ++z)
625       Объявляет — const Index pos = yPos + z;
627       Если (valueMask[pos] != 0 || !node.isValueOn(pos))
627         Переходит к следующей итерации — continue;
629       Если (!node.isValueOn(pos + 1) && distNode.getValue(pos + 1) > mIsovalue)
630         Записывает в valueMask[pos] значение 1
636 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
637   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
638   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM - 1; ++y)
639     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
640     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
641       Объявляет — const Index pos = yPos + z;
643       Если (valueMask[pos] != 0 || !node.isValueOn(pos))
643         Переходит к следующей итерации — continue;
645       Если (!node.isValueOn(pos + BoolLeafNodeType::DIM) && distNode.getValue(pos + BoolLeafNodeType::DIM) > mIsovalue)
647         Записывает в valueMask[pos] значение 1
653 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM - 1; ++x)
654   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
655   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
656     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
657     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
658       Объявляет — const Index pos = yPos + z;
660       Если (valueMask[pos] != 0 || !node.isValueOn(pos))
660         Переходит к следующей итерации — continue;
662       Если (!node.isValueOn(pos + BoolLeafNodeType::DIM * BoolLeafNodeType::DIM) && (distNode.getValue(pos + BoolLeafNodeType::DIM * BoolLeafNodeType::DIM) > mIsovalue))
666         Записывает в valueMask[pos] значение 1
```

<a id="sym-1872690"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsP

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 673 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsP(char * valueMask,const BoolLeafNodeType & node) const
```

AST · строки 673–722

```
675 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
676   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
677   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
678     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
679     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM - 1; ++z)
680       Объявляет — const Index pos = yPos + z;
682       Если (node.isValueOn(pos) && !node.isValueOn(pos + 1))
683         Записывает в valueMask[pos] значение 1
684         Возвращает true
690 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
691   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
692   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM - 1; ++y)
693     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
694     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
695       Объявляет — const Index pos = yPos + z;
697       Если (node.isValueOn(pos) && !node.isValueOn(pos + BoolLeafNodeType::DIM))
698         Записывает в valueMask[pos] значение 1
699         Возвращает true
705 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM - 1; ++x)
706   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
707   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
708     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
709     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
710       Объявляет — const Index pos = yPos + z;
712       Если (node.isValueOn(pos) && !node.isValueOn(pos + BoolLeafNodeType::DIM * BoolLeafNodeType::DIM))
714         Записывает в valueMask[pos] значение 1
715         Возвращает true
721 Возвращает false
```

<a id="sym-1872691"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsN

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 726 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsN(char * valueMask,const BoolLeafNodeType & node,const LeafNodeType & distNode) const
```

AST · строки 726–780

```
729 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
730   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
731   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
732     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
733     Цикл — for (Index z = 1; z < BoolLeafNodeType::DIM; ++z)
734       Объявляет — const Index pos = yPos + z;
736       Если (valueMask[pos] != 0 || !node.isValueOn(pos))
736         Переходит к следующей итерации — continue;
738       Если (!node.isValueOn(pos - 1) && distNode.getValue(pos - 1) > mIsovalue)
739         Записывает в valueMask[pos] значение 1
745 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
746   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
747   Цикл — for (Index y = 1; y < BoolLeafNodeType::DIM; ++y)
748     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
749     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
750       Объявляет — const Index pos = yPos + z;
752       Если (valueMask[pos] != 0 || !node.isValueOn(pos))
752         Переходит к следующей итерации — continue;
754       Если (!node.isValueOn(pos - BoolLeafNodeType::DIM) && distNode.getValue(pos - BoolLeafNodeType::DIM) > mIsovalue)
756         Записывает в valueMask[pos] значение 1
762 Цикл — for (Index x = 1; x < BoolLeafNodeType::DIM; ++x)
763   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
764   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
765     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
766     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
767       Объявляет — const Index pos = yPos + z;
769       Если (valueMask[pos] != 0 || !node.isValueOn(pos))
769         Переходит к следующей итерации — continue;
771       Если (!node.isValueOn(pos - BoolLeafNodeType::DIM * BoolLeafNodeType::DIM) && (distNode.getValue(pos - BoolLeafNodeType::DIM * BoolLeafNodeType::DIM) > mIsovalue))
775         Записывает в valueMask[pos] значение 1
```

<a id="sym-1872692"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsN

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 783 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalInternalNeighborsN(char * valueMask,const BoolLeafNodeType & node) const
```

AST · строки 783–832

```
785 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
786   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
787   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
788     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
789     Цикл — for (Index z = 1; z < BoolLeafNodeType::DIM; ++z)
790       Объявляет — const Index pos = yPos + z;
792       Если (node.isValueOn(pos) && !node.isValueOn(pos - 1))
793         Записывает в valueMask[pos] значение 1
794         Возвращает true
800 Цикл — for (Index x = 0; x < BoolLeafNodeType::DIM; ++x)
801   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
802   Цикл — for (Index y = 1; y < BoolLeafNodeType::DIM; ++y)
803     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
804     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
805       Объявляет — const Index pos = yPos + z;
807       Если (node.isValueOn(pos) && !node.isValueOn(pos - BoolLeafNodeType::DIM))
808         Записывает в valueMask[pos] значение 1
809         Возвращает true
815 Цикл — for (Index x = 1; x < BoolLeafNodeType::DIM; ++x)
816   Объявляет — const Index xPos = x << (2 * BoolLeafNodeType::LOG2DIM);
817   Цикл — for (Index y = 0; y < BoolLeafNodeType::DIM; ++y)
818     Объявляет — const Index yPos = xPos + (y << BoolLeafNodeType::LOG2DIM);
819     Цикл — for (Index z = 0; z < BoolLeafNodeType::DIM; ++z)
820       Объявляет — const Index pos = yPos + z;
822       Если (node.isValueOn(pos) && !node.isValueOn(pos - BoolLeafNodeType::DIM * BoolLeafNodeType::DIM))
824         Записывает в valueMask[pos] значение 1
825         Возвращает true
831 Возвращает false
```

<a id="sym-1872693"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalExternalNeighborsX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 839 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalExternalNeighborsX(char * valueMask,const BoolLeafNodeType & node,const tree::ValueAccessor<const BoolTreeType> & maskAcc,const tree::ValueAccessor<const TreeType> & distAcc) const
```

AST · строки 839–870

```
843 Объявляет — const Coord& origin = node.origin();
844 Объявляет — Coord ijk(0, 0, 0), nijk;
845 Объявляет — int step = -1;
847 Если (UpWind)
848   Записывает в step значение 1
849   Записывает в ijk[0] значение int(BoolLeafNodeType::DIM) - 1
852 Объявляет — const Index xPos = ijk[0] << (2 * int(BoolLeafNodeType::LOG2DIM));
854 Цикл — for (ijk[1] = 0; ijk[1] < int(BoolLeafNodeType::DIM); ++ijk[1])
855   Объявляет — const Index yPos = xPos + (ijk[1] << int(BoolLeafNodeType::LOG2DIM));
857   Цикл — for (ijk[2] = 0; ijk[2] < int(BoolLeafNodeType::DIM); ++ijk[2])
858     Объявляет — const Index pos = yPos + ijk[2];
860     Если (valueMask[pos] == 0 && node.isValueOn(pos))
862       Записывает в nijk значение origin + ijk.offsetBy(step, 0, 0)
864       Если (!maskAcc.isValueOn(nijk) && distAcc.getValue(nijk) > mIsovalue)
865         Записывает в valueMask[pos] значение 1
```

<a id="sym-1872694"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalExternalNeighborsY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 874 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalExternalNeighborsY(char * valueMask,const BoolLeafNodeType & node,const tree::ValueAccessor<const BoolTreeType> & maskAcc,const tree::ValueAccessor<const TreeType> & distAcc) const
```

AST · строки 874–904

```
878 Объявляет — const Coord& origin = node.origin();
879 Объявляет — Coord ijk(0, 0, 0), nijk;
880 Объявляет — int step = -1;
882 Если (UpWind)
883   Записывает в step значение 1
884   Записывает в ijk[1] значение int(BoolLeafNodeType::DIM) - 1
887 Объявляет — const Index yPos = ijk[1] << int(BoolLeafNodeType::LOG2DIM);
889 Цикл — for (ijk[0] = 0; ijk[0] < int(BoolLeafNodeType::DIM); ++ijk[0])
890   Объявляет — const Index xPos = yPos + (ijk[0] << (2 * int(BoolLeafNodeType::LOG2DIM)));
892   Цикл — for (ijk[2] = 0; ijk[2] < int(BoolLeafNodeType::DIM); ++ijk[2])
893     Объявляет — const Index pos = xPos + ijk[2];
895     Если (valueMask[pos] == 0 && node.isValueOn(pos))
897       Записывает в nijk значение origin + ijk.offsetBy(0, step, 0)
898       Если (!maskAcc.isValueOn(nijk) && distAcc.getValue(nijk) > mIsovalue)
899         Записывает в valueMask[pos] значение 1
```

<a id="sym-1872695"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalExternalNeighborsZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 908 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillMaskBoundary::evalExternalNeighborsZ(char * valueMask,const BoolLeafNodeType & node,const tree::ValueAccessor<const BoolTreeType> & maskAcc,const tree::ValueAccessor<const TreeType> & distAcc) const
```

AST · строки 908–936

```
912 Объявляет — const Coord& origin = node.origin();
913 Объявляет — Coord ijk(0, 0, 0), nijk;
914 Объявляет — int step = -1;
916 Если (UpWind)
917   Записывает в step значение 1
918   Записывает в ijk[2] значение int(BoolLeafNodeType::DIM) - 1
921 Цикл — for (ijk[0] = 0; ijk[0] < int(BoolLeafNodeType::DIM); ++ijk[0])
922   Объявляет — const Index xPos = ijk[0] << (2 * int(BoolLeafNodeType::LOG2DIM));
924   Цикл — for (ijk[1] = 0; ijk[1] < int(BoolLeafNodeType::DIM); ++ijk[1])
925     Объявляет — const Index pos = ijk[2] + xPos + (ijk[1] << int(BoolLeafNodeType::LOG2DIM));
927     Если (valueMask[pos] == 0 && node.isValueOn(pos))
929       Записывает в nijk значение origin + ijk.offsetBy(0, 0, step)
930       Если (!maskAcc.isValueOn(nijk) && distAcc.getValue(nijk) > mIsovalue)
931         Записывает в valueMask[pos] значение 1
```

<a id="sym-1872696"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::computeEnclosedRegionMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 952 · function

```
TreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::computeEnclosedRegionMask(const TreeType & tree,typename TreeType::ValueType isovalue,const typename TreeType::template ValueConverter<bool>::Type * fillMask)
```

AST с фрагментами · строки 952–1066

```
955 Операция — using LeafNodeType = typename TreeType::LeafNodeType;
956 Операция — using RootNodeType = typename TreeType::RootNodeType;
957 Операция — using NodeChainType = typename RootNodeType::NodeChainType;
958 Операция — using InternalNodeType = typename NodeChainType::template Get<1>;
960 Операция — using CharTreeType = typename TreeType::template ValueConverter<char>::Type;
961 Операция — using CharLeafNodeType = typename CharTreeType::LeafNodeType;
963 Операция — using BoolTreeType = typename TreeType::template ValueConverter<bool>::Type;
964 Операция — using BoolLeafNodeType = typename BoolTreeType::LeafNodeType;
966 Объявляет — const TreeType* treePt = &tree;
968 Объявляет — size_t numLeafNodes = 0, numInternalNodes = 0;
970 Объявляет — std::vector<const LeafNodeType*> nodes;
971 Объявляет — std::vector<size_t> leafnodeCount;
975 Объявляет — std::vector<const InternalNodeType*> internalNodes;
976 Вызывает treePt->getNodes(internalNodes)
978 Записывает в numInternalNodes значение internalNodes.size()
980 Вызывает leafnodeCount.push_back(0)
981 Цикл — for (size_t n = 0; n < numInternalNodes; ++n)
982   Вызывает leafnodeCount.push_back(leafnodeCount.back() + internalNodes[n]->leafCount())
985 Записывает в numLeafNodes значение leafnodeCount.back()
988 Вызывает nodes.reserve(numLeafNodes)
990 Цикл — for (size_t n = 0; n < numInternalNodes; ++n)
991   Вызывает internalNodes[n]->getNodes(nodes)
996 Объявляет — std::unique_ptr<CharLeafNodeType*[]> maskNodes(new CharLeafNodeType*[numLeafNodes]);
998 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, numLeafNodes), LabelBoundaryVoxels<LeafNodeType>(isovalue, nodes.data(), maskNodes.get()))
1002 Объявляет — typename CharTreeType::Ptr maskTree(new CharTreeType(1));
1004 Объявляет — PopulateTree<CharTreeType> populate(*maskTree, maskNodes.get(), leafnodeCount.data(), 1);
1005 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, numInternalNodes), populate)
1009 Объявляет — std::vector<CharLeafNodeType*> extraMaskNodes;
1011 Если (fillMask)
1013   Объявляет — std::vector<const BoolLeafNodeType*> fillMaskNodes;
1014   Вызывает fillMask->getNodes(fillMaskNodes)
1016   Объявляет — std::unique_ptr<BoolLeafNodeType*[]> boundaryMaskNodes( new BoolLeafNodeType*[fillMaskNodes.size()]);
1019   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, fillMaskNodes.size()), FillMaskBoundary<TreeType>(tree, isovalue, *fillMask, fillMaskNodes.data(), boundaryMaskNodes.get()))
1023   Объявляет — tree::ValueAccessor<CharTreeType> maskAcc(*maskTree);
1025   Цикл — for (size_t n = 0, N = fillMaskNodes.size(); n < N; ++n)
1027     Если (boundaryMaskNodes[n] == nullptr)
1027       Переходит к следующей итерации — continue;
1029     Объявляет — const BoolLeafNodeType& boundaryNode = *boundaryMaskNodes[n];
1030     Объявляет — const Coord& origin = boundaryNode.origin();
1032     Объявляет — CharLeafNodeType* maskNodePt = maskAcc.probeLeaf(origin);
1034     Если (!maskNodePt)
1035       Записывает в maskNodePt значение maskAcc.touchLeaf(origin)
1036       Вызывает extraMaskNodes.push_back(maskNodePt)
1039     Объявляет — char* data = maskNodePt->buffer().data();
1041     Объявляет — typename BoolLeafNodeType::ValueOnCIter it = boundaryNode.cbeginValueOn();
1042     Цикл — for (; it; ++it)
1043       Если (data[it.pos()] != 0)
1043         Записывает в data[it.pos()] значение -1
1046     Операция — delete boundaryMaskNodes[n]
1051 Вызывает tools::traceExteriorBoundaries(*maskTree)
1054 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, numLeafNodes), FlipRegionSign<CharLeafNodeType>(maskNodes.get()))
1057 Если (!extraMaskNodes.empty())
1058   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, extraMaskNodes.size()), FlipRegionSign<CharLeafNodeType>(extraMaskNodes.data()))
1063 Вызывает tools::signedFloodFill(*maskTree)
1065 Возвращает maskTree
```

<a id="sym-1872697"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::computeInteriorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1071 · function

```
TreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::computeInteriorMask(const TreeType & tree,typename TreeType::ValueType iso)
```

AST с фрагментами · строки 1071–1156

```
1073 Операция — using ValueType = typename TreeType::ValueType;
1074 Операция — using LeafNodeType = typename TreeType::LeafNodeType;
1075 Операция — using RootNodeType = typename TreeType::RootNodeType;
1076 Операция — using NodeChainType = typename RootNodeType::NodeChainType;
1077 Операция — using InternalNodeType = typename NodeChainType::template Get<1>;
1079 Операция — using BoolTreeType = typename TreeType::template ValueConverter<bool>::Type;
1080 Операция — using BoolLeafNodeType = typename BoolTreeType::LeafNodeType;
1081 Операция — using BoolRootNodeType = typename BoolTreeType::RootNodeType;
1082 Операция — using BoolNodeChainType = typename BoolRootNodeType::NodeChainType;
1083 Операция — using BoolInternalNodeType = typename BoolNodeChainType::template Get<1>;
1092 Записывает в iso значение std::min(iso, static_cast<ValueType>(tree.background() - math::Tolerance<ValueType>::value()))
1095 Объявляет — size_t numLeafNodes = 0, numInternalNodes = 0;
1097 Объявляет — std::vector<const LeafNodeType*> nodes;
1098 Объявляет — std::vector<size_t> leafnodeCount;
1102 Объявляет — std::vector<const InternalNodeType*> internalNodes;
1103 Вызывает tree.getNodes(internalNodes)
1105 Записывает в numInternalNodes значение internalNodes.size()
1107 Вызывает leafnodeCount.push_back(0)
1108 Цикл — for (size_t n = 0; n < numInternalNodes; ++n)
1109   Вызывает leafnodeCount.push_back(leafnodeCount.back() + internalNodes[n]->leafCount())
1112 Записывает в numLeafNodes значение leafnodeCount.back()
1115 Вызывает nodes.reserve(numLeafNodes)
1117 Цикл — for (size_t n = 0; n < numInternalNodes; ++n)
1118   Вызывает internalNodes[n]->getNodes(nodes)
1123 Объявляет — std::unique_ptr<BoolLeafNodeType*[]> maskNodes(new BoolLeafNodeType*[numLeafNodes]);
1125 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, numLeafNodes), MaskInteriorVoxels<LeafNodeType>(iso, nodes.data(), maskNodes.get()))
1130 Объявляет — typename BoolTreeType::Ptr maskTree(new BoolTreeType(false));
1132 Объявляет — PopulateTree<BoolTreeType> populate(*maskTree, maskNodes.get(), leafnodeCount.data(), false);
1133 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, numInternalNodes), populate)
1137 Объявляет — std::vector<BoolInternalNodeType*> internalMaskNodes;
1138 Вызывает maskTree->getNodes(internalMaskNodes)
1140 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, internalMaskNodes.size()), MaskInteriorTiles<TreeType, BoolInternalNodeType>(iso, tree, internalMaskNodes.data()))
1143 Объявляет — tree::ValueAccessor<const TreeType> acc(tree);
1145 Объявляет — typename BoolTreeType::ValueAllIter it(*maskTree);
1146 Вызывает it.setMaxDepth(BoolTreeType::ValueAllIter::LEAF_DEPTH - 2)
1148 Цикл — for ( ; it; ++it)
1149   Если (acc.getValue(it.getCoord()) < iso)
1150     Вызывает it.setValue(true)
1151     Вызывает it.setActiveState(true)
1155 Возвращает maskTree
```

<a id="sym-1872698"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::MaskIsovalueCrossingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1167 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::MaskIsovalueCrossingVoxels(const InputTreeType & inputTree,const std::vector<const InputLeafNodeType * > & inputLeafNodes,BoolTreeType & maskTree,InputValueType iso)
```

AST · строки 1167–1178

```
1172 Инициализирует — : mInputAccessor(inputTree) , mInputNodes(!inputLeafNodes.empty() ? &inputLeafNodes.front() : nullptr) , mMaskTree(false) , mMaskAccessor(maskTree) , mIsovalue(iso)
1177 Пустое тело функции.
```

<a id="sym-1872699"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::MaskIsovalueCrossingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1180 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::MaskIsovalueCrossingVoxels(MaskIsovalueCrossingVoxels & rhs,tbb::split)
```

AST · строки 1180–1187

```
1181 Инициализирует — : mInputAccessor(rhs.mInputAccessor.tree()) , mInputNodes(rhs.mInputNodes) , mMaskTree(false) , mMaskAccessor(mMaskTree) , mIsovalue(rhs.mIsovalue)
1186 Пустое тело функции.
```

<a id="sym-1872700"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1189 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 1189–1258

```
1191 Объявляет — const InputValueType iso = mIsovalue;
1192 Объявляет — Coord ijk(0, 0, 0);
1194 Объявляет — BoolLeafNodeType* maskNodePt = nullptr;
1196 Цикл — for (size_t n = range.begin(); mInputNodes && (n != range.end()); ++n)
1198   Объявляет — const InputLeafNodeType& node = *mInputNodes[n];
1200   Если (!maskNodePt)
1200     Записывает в maskNodePt значение new BoolLeafNodeType(node.origin(), false)
1201   Иначе
1201     Вызывает maskNodePt->setOrigin(node.origin())
1203   Объявляет — bool collectedData = false;
1205   Цикл — for (typename InputLeafNodeType::ValueOnCIter it = node.cbeginValueOn(); it; ++it)
1207     Объявляет — bool isUnder = *it < iso;
1209     Записывает в ijk значение it.getCoord()
1211     Операция — ++ijk[2]
1212     Объявляет — bool signChange = isUnder != (mInputAccessor.getValue(ijk) < iso);
1213     Операция — --ijk[2]
1215     Если (!signChange)
1216       Операция — --ijk[2]
1217       Записывает в signChange значение isUnder != (mInputAccessor.getValue(ijk) < iso)
1218       Операция — ++ijk[2]
1221     Если (!signChange)
1222       Операция — ++ijk[1]
1223       Записывает в signChange значение isUnder != (mInputAccessor.getValue(ijk) < iso)
1224       Операция — --ijk[1]
1227     Если (!signChange)
1228       Операция — --ijk[1]
1229       Записывает в signChange значение isUnder != (mInputAccessor.getValue(ijk) < iso)
1230       Операция — ++ijk[1]
1233     Если (!signChange)
1234       Операция — ++ijk[0]
1235       Записывает в signChange значение isUnder != (mInputAccessor.getValue(ijk) < iso)
1236       Операция — --ijk[0]
1239     Если (!signChange)
1240       Операция — --ijk[0]
1241       Записывает в signChange значение isUnder != (mInputAccessor.getValue(ijk) < iso)
1242       Операция — ++ijk[0]
1245     Если (signChange)
1246       Записывает в collectedData значение true
1247       Вызывает maskNodePt->setValueOn(it.pos(), true)
1251   Если (collectedData)
1252     Вызывает mMaskAccessor.addLeaf(maskNodePt)
1253     Записывает в maskNodePt значение nullptr
1257 Операция — delete maskNodePt
```

<a id="sym-1872701"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1260 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskIsovalueCrossingVoxels::join(MaskIsovalueCrossingVoxels & rhs)
```

AST · строки 1260–1262

```
1261 Вызывает mMaskAccessor.tree().merge(rhs.mMaskAccessor.tree())
```

<a id="sym-1872702"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::NodeMaskSegment::NodeMaskSegment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1284 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::NodeMaskSegment::NodeMaskSegment()
```

AST · строки 1284–1284

```
1284 Инициализирует — : connections(), mask(false), origin(0,0,0), visited(false)
1284 Пустое тело функции.
```

<a id="sym-1872703"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::nodeMaskSegmentation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1295 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::nodeMaskSegmentation(const NodeType & node,std::vector<typename NodeMaskSegment<NodeType>::Ptr> & segments)
```

AST · строки 1295–1366

```
1298 Операция — using NodeMaskType = typename NodeType::NodeMaskType;
1299 Операция — using NodeMaskSegmentType = NodeMaskSegment<NodeType>;
1300 Операция — using NodeMaskSegmentTypePtr = typename NodeMaskSegmentType::Ptr;
1302 Объявляет — NodeMaskType nodeMask(node.getValueMask());
1303 Объявляет — std::deque<Index> indexList;
1305 Цикл с условием — while (!nodeMask.isOff())
1307   Объявляет — NodeMaskSegmentTypePtr segment(new NodeMaskSegmentType());
1308   Записывает в segment->origin значение node.origin()
1310   Объявляет — NodeMaskType& mask = segment->mask;
1312   Вызывает indexList.push_back(nodeMask.findFirstOn())
1313   Вызывает nodeMask.setOff(indexList.back())
1314   Объявляет — Coord ijk(0, 0, 0);
1316   Цикл с условием — while (!indexList.empty())
1318     Объявляет — const Index pos = indexList.back();
1319     Вызывает indexList.pop_back()
1321     Если (mask.isOn(pos))
1321       Переходит к следующей итерации — continue;
1322     Вызывает mask.setOn(pos)
1324     Записывает в ijk значение NodeType::offsetToLocalCoord(pos)
1326     Объявляет — Index npos = pos - 1;
1327     Если (ijk[2] != 0 && nodeMask.isOn(npos))
1328       Вызывает nodeMask.setOff(npos)
1329       Вызывает indexList.push_back(npos)
1332     Записывает в npos значение pos + 1
1333     Если (ijk[2] != (NodeType::DIM - 1) && nodeMask.isOn(npos))
1334       Вызывает nodeMask.setOff(npos)
1335       Вызывает indexList.push_back(npos)
1338     Записывает в npos значение pos - NodeType::DIM
1339     Если (ijk[1] != 0 && nodeMask.isOn(npos))
1340       Вызывает nodeMask.setOff(npos)
1341       Вызывает indexList.push_back(npos)
1344     Записывает в npos значение pos + NodeType::DIM
1345     Если (ijk[1] != (NodeType::DIM - 1) && nodeMask.isOn(npos))
1346       Вызывает nodeMask.setOff(npos)
1347       Вызывает indexList.push_back(npos)
1350     Записывает в npos значение pos - NodeType::DIM * NodeType::DIM
1351     Если (ijk[0] != 0 && nodeMask.isOn(npos))
1352       Вызывает nodeMask.setOff(npos)
1353       Вызывает indexList.push_back(npos)
1356     Записывает в npos значение pos + NodeType::DIM * NodeType::DIM
1357     Если (ijk[0] != (NodeType::DIM - 1) && nodeMask.isOn(npos))
1358       Вызывает nodeMask.setOff(npos)
1359       Вызывает indexList.push_back(npos)
1364   Вызывает segments.push_back(segment)
```

<a id="sym-1872704"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SegmentNodeMask::SegmentNodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1376 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SegmentNodeMask::SegmentNodeMask(std::vector<NodeType * > & nodes,NodeMaskSegmentVector * nodeMaskArray)
```

AST · строки 1376–1380

```
1377 Инициализирует — : mNodes(!nodes.empty() ? &nodes.front() : nullptr) , mNodeMaskArray(nodeMaskArray)
1379 Пустое тело функции.
```

<a id="sym-1872705"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SegmentNodeMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1382 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::SegmentNodeMask::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1382–1391

```
1383 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1384   Объявляет — NodeType& node = *mNodes[n];
1385   Вызывает nodeMaskSegmentation(node, mNodeMaskArray[n])
1388   Объявляет — Coord& origin = const_cast<Coord&>(node.origin());
1389   Записывает в origin[0] значение static_cast<int>(n)
```

<a id="sym-1872706"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::ConnectNodeMaskSegments

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1406 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::ConnectNodeMaskSegments(const TreeType & tree,NodeMaskSegmentVector * nodeMaskArray)
```

AST · строки 1406–1410

```
1407 Инициализирует — : mTree(&tree) , mNodeMaskArray(nodeMaskArray)
1409 Пустое тело функции.
```

<a id="sym-1872707"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1412 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1412–1533

```
1414 Объявляет — tree::ValueAccessor<const TreeType> acc(*mTree);
1416 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1418   Объявляет — NodeMaskSegmentVector& segments = mNodeMaskArray[n];
1419   Если (segments.empty())
1419     Переходит к следующей итерации — continue;
1421   Объявляет — std::vector<std::set<NodeMaskSegmentType*> > connections(segments.size());
1423   Объявляет — Coord ijk = segments[0]->origin;
1425   Объявляет — const NodeType* node = acc.template probeConstNode<NodeType>(ijk);
1426   Если (!node)
1426     Переходит к следующей итерации — continue;
1430   Обновляет ijk[2] операцией += с NodeType::DIM
1431   Объявляет — const NodeType* nodeZUp = acc.template probeConstNode<NodeType>(ijk);
1432   Обновляет ijk[2] операцией -= с (NodeType::DIM + NodeType::DIM)
1433   Объявляет — const NodeType* nodeZDown = acc.template probeConstNode<NodeType>(ijk);
1434   Обновляет ijk[2] операцией += с NodeType::DIM
1436   Обновляет ijk[1] операцией += с NodeType::DIM
1437   Объявляет — const NodeType* nodeYUp = acc.template probeConstNode<NodeType>(ijk);
1438   Обновляет ijk[1] операцией -= с (NodeType::DIM + NodeType::DIM)
1439   Объявляет — const NodeType* nodeYDown = acc.template probeConstNode<NodeType>(ijk);
1440   Обновляет ijk[1] операцией += с NodeType::DIM
1442   Обновляет ijk[0] операцией += с NodeType::DIM
1443   Объявляет — const NodeType* nodeXUp = acc.template probeConstNode<NodeType>(ijk);
1444   Обновляет ijk[0] операцией -= с (NodeType::DIM + NodeType::DIM)
1445   Объявляет — const NodeType* nodeXDown = acc.template probeConstNode<NodeType>(ijk);
1446   Обновляет ijk[0] операцией += с NodeType::DIM
1448   Объявляет — const Index startPos = node->getValueMask().findFirstOn();
1449   Цикл — for (Index pos = startPos; pos < NodeMaskType::SIZE; ++pos)
1451     Если (!node->isValueOn(pos))
1451       Переходит к следующей итерации — continue;
1453     Записывает в ijk значение NodeType::offsetToLocalCoord(pos)
1455     Ветка препроцессора — #ifdef _MSC_FULL_VER
1456       Ветка препроцессора — #if _MSC_FULL_VER >= 190000000 && _MSC_FULL_VER < 190024210
1458         Объявляет — volatile Index npos = 0;
1459         Ветка препроцессора — #else
1460           Объявляет — Index npos = 0;
1462       Ветка препроцессора — #else
1463         Объявляет — Index npos = 0;
1466     Если (ijk[2] == 0)
1467       Записывает в npos значение pos + (NodeType::DIM - 1)
1468       Если (nodeZDown && nodeZDown->isValueOn(npos))
1469         Объявляет — NodeMaskSegmentType* nsegment = findNodeMaskSegment(mNodeMaskArray[getNodeOffset(*nodeZDown)], npos);
1471         Объявляет — const Index idx = findNodeMaskSegmentIndex(segments, pos);
1472         Вызывает connections[idx].insert(nsegment)
1474     Иначе
1474       Если (ijk[2] == (NodeType::DIM - 1))
1475         Записывает в npos значение pos - (NodeType::DIM - 1)
1476         Если (nodeZUp && nodeZUp->isValueOn(npos))
1477           Объявляет — NodeMaskSegmentType* nsegment = findNodeMaskSegment(mNodeMaskArray[getNodeOffset(*nodeZUp)], npos);
1479           Объявляет — const Index idx = findNodeMaskSegmentIndex(segments, pos);
1480           Вызывает connections[idx].insert(nsegment)
1484     Если (ijk[1] == 0)
1485       Записывает в npos значение pos + (NodeType::DIM - 1) * NodeType::DIM
1486       Если (nodeYDown && nodeYDown->isValueOn(npos))
1487         Объявляет — NodeMaskSegmentType* nsegment = findNodeMaskSegment(mNodeMaskArray[getNodeOffset(*nodeYDown)], npos);
1489         Объявляет — const Index idx = findNodeMaskSegmentIndex(segments, pos);
1490         Вызывает connections[idx].insert(nsegment)
1492     Иначе
1492       Если (ijk[1] == (NodeType::DIM - 1))
1493         Записывает в npos значение pos - (NodeType::DIM - 1) * NodeType::DIM
1494         Если (nodeYUp && nodeYUp->isValueOn(npos))
1495           Объявляет — NodeMaskSegmentType* nsegment = findNodeMaskSegment(mNodeMaskArray[getNodeOffset(*nodeYUp)], npos);
1497           Объявляет — const Index idx = findNodeMaskSegmentIndex(segments, pos);
1498           Вызывает connections[idx].insert(nsegment)
1502     Если (ijk[0] == 0)
1503       Записывает в npos значение pos + (NodeType::DIM - 1) * NodeType::DIM * NodeType::DIM
1504       Если (nodeXDown && nodeXDown->isValueOn(npos))
1505         Объявляет — NodeMaskSegmentType* nsegment = findNodeMaskSegment(mNodeMaskArray[getNodeOffset(*nodeXDown)], npos);
1507         Объявляет — const Index idx = findNodeMaskSegmentIndex(segments, pos);
1508         Вызывает connections[idx].insert(nsegment)
1510     Иначе
1510       Если (ijk[0] == (NodeType::DIM - 1))
1511         Записывает в npos значение pos - (NodeType::DIM - 1) * NodeType::DIM * NodeType::DIM
1512         Если (nodeXUp && nodeXUp->isValueOn(npos))
1513           Объявляет — NodeMaskSegmentType* nsegment = findNodeMaskSegment(mNodeMaskArray[getNodeOffset(*nodeXUp)], npos);
1515           Объявляет — const Index idx = findNodeMaskSegmentIndex(segments, pos);
1516           Вызывает connections[idx].insert(nsegment)
1521   Цикл — for (size_t i = 0, I = connections.size(); i < I; ++i)
1523     Объявляет — typename std::set<NodeMaskSegmentType*>::iterator it = connections[i].begin(), end = connections[i].end();
1526     Объявляет — std::vector<NodeMaskSegmentType*>& segmentConnections = segments[i]->connections;
1527     Вызывает segmentConnections.reserve(connections.size())
1528     Цикл — for (; it != end; ++it)
1529       Вызывает segmentConnections.push_back(*it)
```

<a id="sym-1872708"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::getNodeOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1537 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::getNodeOffset(const NodeType & node)
```

AST · строки 1537–1539

```
1538 Возвращает static_cast<size_t>(node.origin()[0])
```

<a id="sym-1872709"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::findNodeMaskSegment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1542 · function

```
NodeMaskSegmentType * openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::findNodeMaskSegment(NodeMaskSegmentVector & segments,Index pos)
```

AST · строки 1542–1554

```
1544 Объявляет — NodeMaskSegmentType* segment = nullptr;
1546 Цикл — for (size_t n = 0, N = segments.size(); n < N; ++n)
1547   Если (segments[n]->mask.isOn(pos))
1548     Записывает в segment значение segments[n].get()
1549     Выходит из ближайшего цикла или switch — break;
1553 Возвращает segment
```

<a id="sym-1872710"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::findNodeMaskSegmentIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1557 · function

```
Index openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ConnectNodeMaskSegments::findNodeMaskSegmentIndex(NodeMaskSegmentVector & segments,Index pos)
```

AST · строки 1557–1563

```
1559 Цикл — for (Index n = 0, N = Index(segments.size()); n < N; ++n)
1560   Если (segments[n]->mask.isOn(pos))
1560     Возвращает n
1562 Возвращает Index(-1)
```

<a id="sym-1872711"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::MaskSegmentGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1577 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::MaskSegmentGroup(const std::vector<NodeMaskSegmentType * > & segments)
```

AST · строки 1577–1581

```
1578 Инициализирует — : mSegments(!segments.empty() ? &segments.front() : nullptr) , mTree(new TreeType(false))
1580 Пустое тело функции.
```

<a id="sym-1872712"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::MaskSegmentGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1583 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::MaskSegmentGroup(const MaskSegmentGroup & rhs,tbb::split)
```

AST · строки 1583–1587

```
1584 Инициализирует — : mSegments(rhs.mSegments) , mTree(new TreeType(false))
1586 Пустое тело функции.
```

<a id="sym-1872713"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1589 · function

```
TreeTypePtr & openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::mask()
```

Границы Ctags · строки 1589–1589

```
1589 Возвращает mTree
```

<a id="sym-1872714"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1591 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::join(MaskSegmentGroup & rhs)
```

Передаёт управление mTree->merge с аргументами *rhs.mTree. Сам вызов записан как отдельная инструкция.

AST · строки 1591–1591

```
1591 Вызывает mTree->merge(*rhs.mTree)
```

<a id="sym-1872715"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1593 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskSegmentGroup::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 1593–1602

```
1595 Объявляет — tree::ValueAccessor<TreeType> acc(*mTree);
1597 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1598   Объявляет — NodeMaskSegmentType& segment = *mSegments[n];
1599   Объявляет — LeafNodeType* node = acc.touchLeaf(segment.origin);
1600   Обновляет node->getValueMask() операцией |= с segment.mask
```

<a id="sym-1872716"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::ExpandLeafNodeRegion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1625 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::ExpandLeafNodeRegion(const TreeType & distTree,BoolTreeType & maskTree,std::vector<BoolLeafNodeType * > & maskNodes)
```

AST · строки 1625–1632

```
1627 Инициализирует — : mDistTree(&distTree) , mMaskTree(&maskTree) , mMaskNodes(!maskNodes.empty() ? &maskNodes.front() : nullptr) , mNewMaskTree(false)
1631 Пустое тело функции.
```

<a id="sym-1872717"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::ExpandLeafNodeRegion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1634 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::ExpandLeafNodeRegion(const ExpandLeafNodeRegion & rhs,tbb::split)
```

AST · строки 1634–1640

```
1635 Инициализирует — : mDistTree(rhs.mDistTree) , mMaskTree(rhs.mMaskTree) , mMaskNodes(rhs.mMaskNodes) , mNewMaskTree(false)
1639 Пустое тело функции.
```

<a id="sym-1872718"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::newMaskTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1642 · function

```
BoolTreeType & openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::newMaskTree()
```

Границы Ctags · строки 1642–1642

```
1642 Возвращает mNewMaskTree
```

<a id="sym-1872719"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1644 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::join(ExpandLeafNodeRegion & rhs)
```

Передаёт управление mNewMaskTree.merge с аргументами rhs.mNewMaskTree. Сам вызов записан как отдельная инструкция.

AST · строки 1644–1644

```
1644 Вызывает mNewMaskTree.merge(rhs.mNewMaskTree)
```

<a id="sym-1872720"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1646 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 1646–1734

```
1648 Операция — using NodeType = LeafNodeType;
1650 Объявляет — tree::ValueAccessor<const TreeType> distAcc(*mDistTree);
1651 Объявляет — tree::ValueAccessor<const BoolTreeType> maskAcc(*mMaskTree);
1652 Объявляет — tree::ValueAccessor<BoolTreeType> newMaskAcc(mNewMaskTree);
1654 Объявляет — NodeMaskType maskZUp, maskZDown, maskYUp, maskYDown, maskXUp, maskXDown;
1656 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1658   Объявляет — BoolLeafNodeType& maskNode = *mMaskNodes[n];
1659   Если (maskNode.isEmpty())
1659     Переходит к следующей итерации — continue;
1661   Объявляет — Coord ijk = maskNode.origin(), nijk;
1663   Объявляет — const LeafNodeType* distNode = distAcc.probeConstLeaf(ijk);
1664   Если (!distNode)
1664     Переходит к следующей итерации — continue;
1666   Объявляет — const ValueType *dataZUp = nullptr, *dataZDown = nullptr, *dataYUp = nullptr, *dataYDown = nullptr, *dataXUp = nullptr, *dataXDown = nullptr;
1670   Обновляет ijk[2] операцией += с NodeType::DIM
1671   Вызывает getData(ijk, distAcc, maskAcc, maskZUp, dataZUp)
1672   Обновляет ijk[2] операцией -= с (NodeType::DIM + NodeType::DIM)
1673   Вызывает getData(ijk, distAcc, maskAcc, maskZDown, dataZDown)
1674   Обновляет ijk[2] операцией += с NodeType::DIM
1676   Обновляет ijk[1] операцией += с NodeType::DIM
1677   Вызывает getData(ijk, distAcc, maskAcc, maskYUp, dataYUp)
1678   Обновляет ijk[1] операцией -= с (NodeType::DIM + NodeType::DIM)
1679   Вызывает getData(ijk, distAcc, maskAcc, maskYDown, dataYDown)
1680   Обновляет ijk[1] операцией += с NodeType::DIM
1682   Обновляет ijk[0] операцией += с NodeType::DIM
1683   Вызывает getData(ijk, distAcc, maskAcc, maskXUp, dataXUp)
1684   Обновляет ijk[0] операцией -= с (NodeType::DIM + NodeType::DIM)
1685   Вызывает getData(ijk, distAcc, maskAcc, maskXDown, dataXDown)
1686   Обновляет ijk[0] операцией += с NodeType::DIM
1688   Цикл — for (typename BoolLeafNodeType::ValueOnIter it = maskNode.beginValueOn(); it; ++it)
1690     Объявляет — const Index pos = it.pos();
1691     Объявляет — const ValueType val = std::abs(distNode->getValue(pos));
1693     Записывает в ijk значение BoolLeafNodeType::offsetToLocalCoord(pos)
1694     Записывает в nijk значение ijk + maskNode.origin()
1696     Если (dataZUp && ijk[2] == (BoolLeafNodeType::DIM - 1))
1697       Объявляет — const Index npos = pos - (NodeType::DIM - 1);
1698       Если (maskZUp.isOn(npos) && std::abs(dataZUp[npos]) > val)
1699         Вызывает newMaskAcc.setValueOn(nijk.offsetBy(0, 0, 1))
1701     Иначе
1701       Если (dataZDown && ijk[2] == 0)
1702         Объявляет — const Index npos = pos + (NodeType::DIM - 1);
1703         Если (maskZDown.isOn(npos) && std::abs(dataZDown[npos]) > val)
1704           Вызывает newMaskAcc.setValueOn(nijk.offsetBy(0, 0, -1))
1708     Если (dataYUp && ijk[1] == (BoolLeafNodeType::DIM - 1))
1709       Объявляет — const Index npos = pos - (NodeType::DIM - 1) * NodeType::DIM;
1710       Если (maskYUp.isOn(npos) && std::abs(dataYUp[npos]) > val)
1711         Вызывает newMaskAcc.setValueOn(nijk.offsetBy(0, 1, 0))
1713     Иначе
1713       Если (dataYDown && ijk[1] == 0)
1714         Объявляет — const Index npos = pos + (NodeType::DIM - 1) * NodeType::DIM;
1715         Если (maskYDown.isOn(npos) && std::abs(dataYDown[npos]) > val)
1716           Вызывает newMaskAcc.setValueOn(nijk.offsetBy(0, -1, 0))
1720     Если (dataXUp && ijk[0] == (BoolLeafNodeType::DIM - 1))
1721       Объявляет — const Index npos = pos - (NodeType::DIM - 1) * NodeType::DIM * NodeType::DIM;
1722       Если (maskXUp.isOn(npos) && std::abs(dataXUp[npos]) > val)
1723         Вызывает newMaskAcc.setValueOn(nijk.offsetBy(1, 0, 0))
1725     Иначе
1725       Если (dataXDown && ijk[0] == 0)
1726         Объявляет — const Index npos = pos + (NodeType::DIM - 1) * NodeType::DIM * NodeType::DIM;
1727         Если (maskXDown.isOn(npos) && std::abs(dataXDown[npos]) > val)
1728           Вызывает newMaskAcc.setValueOn(nijk.offsetBy(-1, 0, 0))
```

<a id="sym-1872721"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::getData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1739 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandLeafNodeRegion::getData(const Coord & ijk,tree::ValueAccessor<const TreeType> & distAcc,tree::ValueAccessor<const BoolTreeType> & maskAcc,NodeMaskType & mask,const ValueType * & data)
```

AST · строки 1739–1750

```
1743 Объявляет — const LeafNodeType* node = distAcc.probeConstLeaf(ijk);
1744 Если (node)
1745   Записывает в data значение node->buffer().data()
1746   Записывает в mask значение node->getValueMask()
1747   Объявляет — const BoolLeafNodeType* maskNodePt = maskAcc.probeConstLeaf(ijk);
1748   Если (maskNodePt)
1748     Обновляет mask операцией -= с maskNodePt->getValueMask()
```

<a id="sym-1872722"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillLeafNodeVoxels::FillLeafNodeVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1768 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillLeafNodeVoxels::FillLeafNodeVoxels(const TreeType & tree,std::vector<BoolLeafNodeType * > & maskNodes)
```

AST · строки 1768–1771

```
1769 Инициализирует — : mTree(&tree), mMaskNodes(!maskNodes.empty() ? &maskNodes.front() : nullptr)
1770 Пустое тело функции.
```

<a id="sym-1872723"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillLeafNodeVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1773 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FillLeafNodeVoxels::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1773–1855

```
1775 Объявляет — tree::ValueAccessor<const TreeType> distAcc(*mTree);
1777 Объявляет — std::vector<Index> indexList;
1778 Вызывает indexList.reserve(NodeMaskType::SIZE)
1780 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1782   Объявляет — BoolLeafNodeType& maskNode = *mMaskNodes[n];
1784   Объявляет — const LeafNodeType * distNode = distAcc.probeConstLeaf(maskNode.origin());
1785   Если (!distNode)
1785     Переходит к следующей итерации — continue;
1787   Объявляет — NodeMaskType mask(distNode->getValueMask());
1788   Объявляет — NodeMaskType& narrowbandMask = maskNode.getValueMask();
1790   Цикл — for (Index pos = narrowbandMask.findFirstOn(); pos < NodeMaskType::SIZE; ++pos)
1791     Если (narrowbandMask.isOn(pos))
1791       Вызывает indexList.push_back(pos)
1794   Обновляет mask операцией -= с narrowbandMask
1795   Вызывает narrowbandMask.setOff()
1797   Объявляет — const ValueType* data = distNode->buffer().data();
1798   Объявляет — Coord ijk(0, 0, 0);
1800   Цикл с условием — while (!indexList.empty())
1802     Объявляет — const Index pos = indexList.back();
1803     Вызывает indexList.pop_back()
1805     Если (narrowbandMask.isOn(pos))
1805       Переходит к следующей итерации — continue;
1806     Вызывает narrowbandMask.setOn(pos)
1808     Объявляет — const ValueType dist = std::abs(data[pos]);
1810     Записывает в ijk значение LeafNodeType::offsetToLocalCoord(pos)
1812     Объявляет — Index npos = pos - 1;
1813     Если (ijk[2] != 0 && mask.isOn(npos) && std::abs(data[npos]) > dist)
1814       Вызывает mask.setOff(npos)
1815       Вызывает indexList.push_back(npos)
1818     Записывает в npos значение pos + 1
1819     Если ((ijk[2] != (LeafNodeType::DIM - 1)) && mask.isOn(npos) && std::abs(data[npos]) > dist)
1822       Вызывает mask.setOff(npos)
1823       Вызывает indexList.push_back(npos)
1826     Записывает в npos значение pos - LeafNodeType::DIM
1827     Если (ijk[1] != 0 && mask.isOn(npos) && std::abs(data[npos]) > dist)
1828       Вызывает mask.setOff(npos)
1829       Вызывает indexList.push_back(npos)
1832     Записывает в npos значение pos + LeafNodeType::DIM
1833     Если ((ijk[1] != (LeafNodeType::DIM - 1)) && mask.isOn(npos) && std::abs(data[npos]) > dist)
1836       Вызывает mask.setOff(npos)
1837       Вызывает indexList.push_back(npos)
1840     Записывает в npos значение pos - LeafNodeType::DIM * LeafNodeType::DIM
1841     Если (ijk[0] != 0 && mask.isOn(npos) && std::abs(data[npos]) > dist)
1842       Вызывает mask.setOff(npos)
1843       Вызывает indexList.push_back(npos)
1846     Записывает в npos значение pos + LeafNodeType::DIM * LeafNodeType::DIM
1847     Если ((ijk[0] != (LeafNodeType::DIM - 1)) && mask.isOn(npos) && std::abs(data[npos]) > dist)
1850       Вызывает mask.setOff(npos)
1851       Вызывает indexList.push_back(npos)
```

<a id="sym-1872724"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandNarrowbandMask::ExpandNarrowbandMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1869 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandNarrowbandMask::ExpandNarrowbandMask(const TreeType & tree,std::vector<BoolTreeTypePtr> & segments)
```

AST · строки 1869–1872

```
1870 Инициализирует — : mTree(&tree), mSegments(!segments.empty() ? &segments.front() : nullptr)
1871 Пустое тело функции.
```

<a id="sym-1872725"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandNarrowbandMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1874 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ExpandNarrowbandMask::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1874–1906

```
1876 Объявляет — const TreeType& distTree = *mTree;
1877 Объявляет — std::vector<BoolLeafNodeType*> nodes;
1879 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1881   Объявляет — BoolTreeType& narrowBandMask = *mSegments[n];
1883   Объявляет — BoolTreeType candidateMask(narrowBandMask, false, TopologyCopy());
1885   Цикл с условием — while (true)
1887     Вызывает nodes.clear()
1888     Вызывает candidateMask.getNodes(nodes)
1889     Если (nodes.empty())
1889       Выходит из ближайшего цикла или switch — break;
1891     Объявляет — const tbb::blocked_range<size_t> nodeRange(0, nodes.size());
1893     Вызывает tbb::parallel_for(nodeRange, FillLeafNodeVoxels<TreeType>(distTree, nodes))
1895     Вызывает narrowBandMask.topologyUnion(candidateMask)
1897     Объявляет — ExpandLeafNodeRegion<TreeType> op(distTree, narrowBandMask, nodes);
1898     Вызывает tbb::parallel_reduce(nodeRange, op)
1900     Если (op.newMaskTree().empty())
1900       Выходит из ближайшего цикла или switch — break;
1902     Вызывает candidateMask.clear()
1903     Вызывает candidateMask.merge(op.newMaskTree())
```

<a id="sym-1872726"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FloodFillSign::FloodFillSign

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1923 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FloodFillSign::FloodFillSign(const TreeType & tree,std::vector<TreeTypePtr> & segments)
```

AST · строки 1923–1952

```
1924 Инициализирует — : mTree(&tree) , mSegments(!segments.empty() ? &segments.front() : nullptr) , mMinValue(ValueType(0.0))
1928 Объявляет — ValueType minSDFValue = std::numeric_limits<ValueType>::max();
1931 Объявляет — std::vector<const InternalNodeType*> nodes;
1932 Вызывает tree.getNodes(nodes)
1934 Если (!nodes.empty())
1935   Объявляет — FindMinTileValue<InternalNodeType> minOp(nodes.data());
1936   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, nodes.size()), minOp)
1937   Записывает в minSDFValue значение std::min(minSDFValue, minOp.minValue)
1941 Если (minSDFValue > ValueType(0.0))
1942   Объявляет — std::vector<const LeafNodeType*> nodes;
1943   Вызывает tree.getNodes(nodes)
1944   Если (!nodes.empty())
1945     Объявляет — FindMinVoxelValue<LeafNodeType> minOp(nodes.data());
1946     Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, nodes.size()), minOp)
1947     Записывает в minSDFValue значение std::min(minSDFValue, minOp.minValue)
1951 Записывает в mMinValue значение minSDFValue
```

<a id="sym-1872727"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FloodFillSign::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1954 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::FloodFillSign::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1954–1960

```
1955 Объявляет — const ValueType interiorValue = -std::abs(mMinValue);
1956 Объявляет — const ValueType exteriorValue = std::abs(mTree->background());
1957 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1958   Вызывает tools::signedFloodFillWithValues(*mSegments[n], exteriorValue, interiorValue)
```

<a id="sym-1872728"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::MaskedCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1981 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::MaskedCopy(const TreeType & tree,std::vector<TreeTypePtr> & segments,std::vector<BoolTreeTypePtr> & masks)
```

AST · строки 1981–1987

```
1983 Инициализирует — : mTree(&tree) , mSegments(!segments.empty() ? &segments.front() : nullptr) , mMasks(!masks.empty() ? &masks.front() : nullptr)
1986 Пустое тело функции.
```

<a id="sym-1872729"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 1989 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1989–2004

```
1991 Объявляет — std::vector<const BoolLeafNodeType*> nodes;
1993 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1995   Объявляет — const BoolTreeType& mask = *mMasks[n];
1997   Вызывает nodes.clear()
1998   Вызывает mask.getNodes(nodes)
2000   Объявляет — Copy op(*mTree, nodes);
2001   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, nodes.size()), op)
2002   Записывает в mSegments[n] значение op.outputTree()
```

<a id="sym-1872730"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::Copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2009 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::Copy(const TreeType & inputTree,std::vector<const BoolLeafNodeType * > & maskNodes)
```

AST · строки 2009–2014

```
2010 Инициализирует — : mInputTree(&inputTree) , mMaskNodes(!maskNodes.empty() ? &maskNodes.front() : nullptr) , mOutputTreePtr(new TreeType(inputTree.background()))
2013 Пустое тело функции.
```

<a id="sym-1872731"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::Copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2016 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::Copy(const Copy & rhs,tbb::split)
```

AST · строки 2016–2021

```
2017 Инициализирует — : mInputTree(rhs.mInputTree) , mMaskNodes(rhs.mMaskNodes) , mOutputTreePtr(new TreeType(mInputTree->background()))
2020 Пустое тело функции.
```

<a id="sym-1872732"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::outputTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2023 · function

```
TreeTypePtr & openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::outputTree()
```

Границы Ctags · строки 2023–2023

```
2023 Возвращает mOutputTreePtr
```

<a id="sym-1872733"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2025 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::join(Copy & rhs)
```

Передаёт управление mOutputTreePtr->merge с аргументами *rhs.mOutputTreePtr. Сам вызов записан как отдельная инструкция.

AST · строки 2025–2025

```
2025 Вызывает mOutputTreePtr->merge(*rhs.mOutputTreePtr)
```

<a id="sym-1872734"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2027 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::MaskedCopy::Copy::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 2027–2058

```
2029 Объявляет — tree::ValueAccessor<const TreeType> inputAcc(*mInputTree);
2030 Объявляет — tree::ValueAccessor<TreeType> outputAcc(*mOutputTreePtr);
2032 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2034   Объявляет — const BoolLeafNodeType& maskNode = *mMaskNodes[n];
2035   Если (maskNode.isEmpty())
2035     Переходит к следующей итерации — continue;
2037   Объявляет — const Coord& ijk = maskNode.origin();
2039   Объявляет — const LeafNodeType* inputNode = inputAcc.probeConstLeaf(ijk);
2040   Если (inputNode)
2042     Объявляет — LeafNodeType* outputNode = outputAcc.touchLeaf(ijk);
2044     Цикл — for (typename BoolLeafNodeType::ValueOnCIter it = maskNode.cbeginValueOn(); it; ++it)
2047       Объявляет — const Index idx = it.pos();
2048       Вызывает outputNode->setValueOn(idx, inputNode->getValue(idx))
2050   Иначе
2051     Объявляет — const int valueDepth = inputAcc.getValueDepth(ijk);
2052     Если (valueDepth >= 0)
2053       Вызывает outputAcc.addTile(TreeType::RootNodeType::LEVEL - valueDepth, ijk, inputAcc.getValue(ijk), true)
```

<a id="sym-1872735"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ComputeActiveVoxelCount::ComputeActiveVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2078 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ComputeActiveVoxelCount::ComputeActiveVoxelCount(std::vector<VolumePtrType> & segments,size_t * countArray)
```

AST · строки 2078–2082

```
2079 Инициализирует — : mSegments(!segments.empty() ? &segments.front() : nullptr) , mCountArray(countArray)
2081 Пустое тело функции.
```

<a id="sym-1872736"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ComputeActiveVoxelCount::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2084 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::ComputeActiveVoxelCount::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2084–2088

```
2085 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2086   Записывает в mCountArray[n] значение mSegments[n]->activeVoxelCount()
```

<a id="sym-1872737"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GreaterCount::GreaterCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2097 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GreaterCount::GreaterCount(const size_t * countArray)
```

AST · строки 2097–2097

```
2097 Инициализирует — : mCountArray(countArray)
2097 Пустое тело функции.
```

<a id="sym-1872738"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GreaterCount::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2099 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GreaterCount::operator () (const size_t & lhs,const size_t & rhs) const
```

AST · строки 2099–2102

```
2101 Возвращает (mCountArray[lhs] > mCountArray[rhs])
```

<a id="sym-1872739"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::constructMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2116 · function

```
BoolTreePtrType openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::constructMask(const TreeType &,BoolTreePtrType & maskTree)
```

AST · строки 2116–2117

```
2117 Возвращает maskTree
```

<a id="sym-1872740"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2118 · function

```
TreeTypePtr openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::construct(const TreeType &,TreeTypePtr & tree)
```

AST · строки 2118–2118

```
2118 Возвращает tree
```

<a id="sym-1872741"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::constructMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2134 · function

```
BoolGridPtrType openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::constructMask(const GridType & grid,BoolTreePtrType & maskTree)
```

AST · строки 2134–2138

```
2135 Объявляет — BoolGridPtrType maskGrid(BoolGridType::create(maskTree));
2136 Вызывает maskGrid->setTransform(grid.transform().copy())
2137 Возвращает maskGrid
```

<a id="sym-1872742"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2140 · function

```
GridTypePtr openvdb::OPENVDB_VERSION_NAME::tools::level_set_util_internal::GridOrTreeConstructor::construct(const GridType & grid,TreeTypePtr & maskTree)
```

AST · строки 2140–2145

```
2141 Объявляет — GridTypePtr maskGrid(GridType::create(maskTree));
2142 Вызывает maskGrid->setTransform(grid.transform().copy())
2143 Вызывает maskGrid->insertMeta(grid)
2144 Возвращает maskGrid
```

<a id="sym-1872743"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2159 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::sdfToFogVolume(GridType & grid,typename GridType::ValueType cutoffDistance)
```

AST · строки 2159–2267

```
2161 Операция — using ValueType = typename GridType::ValueType;
2162 Операция — using TreeType = typename GridType::TreeType;
2163 Операция — using LeafNodeType = typename TreeType::LeafNodeType;
2164 Операция — using RootNodeType = typename TreeType::RootNodeType;
2165 Операция — using NodeChainType = typename RootNodeType::NodeChainType;
2166 Операция — using InternalNodeType = typename NodeChainType::template Get<1>;
2170 Объявляет — TreeType& tree = grid.tree();
2172 Объявляет — size_t numLeafNodes = 0, numInternalNodes = 0;
2174 Объявляет — std::vector<LeafNodeType*> nodes;
2175 Объявляет — std::vector<size_t> leafnodeCount;
2179 Объявляет — std::vector<InternalNodeType*> internalNodes;
2180 Вызывает tree.getNodes(internalNodes)
2182 Записывает в numInternalNodes значение internalNodes.size()
2184 Вызывает leafnodeCount.push_back(0)
2185 Цикл — for (size_t n = 0; n < numInternalNodes; ++n)
2186   Вызывает leafnodeCount.push_back(leafnodeCount.back() + internalNodes[n]->leafCount())
2189 Записывает в numLeafNodes значение leafnodeCount.back()
2192 Вызывает nodes.reserve(numLeafNodes)
2194 Цикл — for (size_t n = 0; n < numInternalNodes; ++n)
2195   Вызывает internalNodes[n]->stealNodes(nodes, tree.background(), false)
2199 Объявляет — ValueType minSDFValue = std::numeric_limits<ValueType>::max();
2202 Объявляет — level_set_util_internal::FindMinTileValue<InternalNodeType> minOp(internalNodes.data());
2203 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, internalNodes.size()), minOp)
2204 Записывает в minSDFValue значение std::min(minSDFValue, minOp.minValue)
2207 Если (minSDFValue > ValueType(0.0))
2208   Объявляет — level_set_util_internal::FindMinVoxelValue<LeafNodeType> minOp(nodes.data());
2209   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, nodes.size()), minOp)
2210   Записывает в minSDFValue значение std::min(minSDFValue, minOp.minValue)
2213 Записывает в cutoffDistance значение -std::abs(cutoffDistance)
2214 Записывает в cutoffDistance значение minSDFValue > cutoffDistance ? minSDFValue : cutoffDistance
2220 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), level_set_util_internal::SDFVoxelsToFogVolume<LeafNodeType>(nodes.data(), cutoffDistance))
2224 Объявляет — typename TreeType::Ptr newTree(new TreeType(ValueType(0.0)));
2226 Объявляет — level_set_util_internal::PopulateTree<TreeType> populate( *newTree, nodes.data(), leafnodeCount.data(), 0);
2228 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, numInternalNodes), populate)
2231 Объявляет — std::vector<InternalNodeType*> internalNodes;
2232 Вызывает newTree->getNodes(internalNodes)
2234 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, internalNodes.size()), level_set_util_internal::SDFTilesToFogVolume<TreeType, InternalNodeType>( tree, internalNodes.data()))
2239 Объявляет — tree::ValueAccessor<const TreeType> acc(tree);
2241 Объявляет — typename TreeType::ValueAllIter it(*newTree);
2242 Вызывает it.setMaxDepth(TreeType::ValueAllIter::LEAF_DEPTH - 2)
2244 Цикл — for ( ; it; ++it)
2245   Если (acc.getValue(it.getCoord()) < ValueType(0.0))
2246     Вызывает it.setValue(ValueType(1.0))
2247     Вызывает it.setActiveState(true)
2255 Объявляет — typename TreeType::ValueAllIter it(tree);
2256 Вызывает it.setMaxDepth(TreeType::ValueAllIter::ROOT_DEPTH)
2257 Цикл — for ( ; it; ++it)
2258   Если (it.getValue() < ValueType(0.0))
2259     Вызывает newTree->addTile(TreeType::ValueAllIter::ROOT_LEVEL, it.getCoord(), ValueType(1.0), true)
2265 Вызывает grid.setTree(newTree)
2266 Вызывает grid.setGridClass(GRID_FOG_VOLUME)
```

<a id="sym-1872744"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfInteriorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2275 · function

```
GridOrTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::sdfInteriorMask(const GridOrTreeType & volume,typename GridOrTreeType::ValueType isovalue)
```

AST · строки 2275–2285

```
2277 Операция — using TreeType = typename TreeAdapter<GridOrTreeType>::TreeType;
2278 Объявляет — const TreeType& tree = TreeAdapter<GridOrTreeType>::tree(volume);
2280 Операция — using BoolTreePtrType = typename TreeType::template ValueConverter<bool>::Type::Ptr;
2281 Объявляет — BoolTreePtrType mask = level_set_util_internal::computeInteriorMask(tree, isovalue);
2283 Возвращает level_set_util_internal::GridOrTreeConstructor<GridOrTreeType>::constructMask( volume, mask)
```

<a id="sym-1872745"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractEnclosedRegion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2290 · function

```
GridOrTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractEnclosedRegion(const GridOrTreeType & volume,typename GridOrTreeType::ValueType isovalue,const typename TreeAdapter<GridOrTreeType>::TreeType::template ValueConverter<bool>::Type * fillMask)
```

AST · строки 2290–2307

```
2295 Операция — using TreeType = typename TreeAdapter<GridOrTreeType>::TreeType;
2296 Объявляет — const TreeType& tree = TreeAdapter<GridOrTreeType>::tree(volume);
2298 Операция — using CharTreePtrType = typename TreeType::template ValueConverter<char>::Type::Ptr;
2299 Объявляет — CharTreePtrType regionMask = level_set_util_internal::computeEnclosedRegionMask( tree, isovalue, fillMask);
2302 Операция — using BoolTreePtrType = typename TreeType::template ValueConverter<bool>::Type::Ptr;
2303 Объявляет — BoolTreePtrType mask = level_set_util_internal::computeInteriorMask(*regionMask, 0);
2305 Возвращает level_set_util_internal::GridOrTreeConstructor<GridOrTreeType>::constructMask( volume, mask)
```

<a id="sym-1872746"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractIsosurfaceMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2315 · function

```
GridOrTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractIsosurfaceMask(const GridOrTreeType & volume,typename GridOrTreeType::ValueType isovalue)
```

AST · строки 2315–2331

```
2317 Операция — using TreeType = typename TreeAdapter<GridOrTreeType>::TreeType;
2318 Объявляет — const TreeType& tree = TreeAdapter<GridOrTreeType>::tree(volume);
2320 Объявляет — std::vector<const typename TreeType::LeafNodeType*> nodes;
2321 Вызывает tree.getNodes(nodes)
2323 Операция — using BoolTreeType = typename TreeType::template ValueConverter<bool>::Type;
2324 Объявляет — typename BoolTreeType::Ptr mask(new BoolTreeType(false));
2326 Объявляет — level_set_util_internal::MaskIsovalueCrossingVoxels<TreeType> op(tree, nodes, *mask, isovalue);
2327 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, nodes.size()), op)
2329 Возвращает level_set_util_internal::GridOrTreeConstructor<GridOrTreeType>::constructMask( volume, mask)
```

<a id="sym-1872747"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractActiveVoxelSegmentMasks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2339 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::extractActiveVoxelSegmentMasks(const GridOrTreeType & volume,std::vector<typename GridOrTreeType::template ValueConverter<bool>::Type::Ptr> & masks)
```

AST · строки 2339–2498

```
2342 Операция — using TreeType = typename TreeAdapter<GridOrTreeType>::TreeType;
2343 Операция — using BoolTreeType = typename TreeType::template ValueConverter<bool>::Type;
2344 Операция — using BoolTreePtrType = typename BoolTreeType::Ptr;
2345 Операция — using BoolLeafNodeType = typename BoolTreeType::LeafNodeType;
2346 Операция — using BoolGridOrTreePtrType = typename GridOrTreeType::template ValueConverter<bool>::Type::Ptr;
2348 Операция — using NodeMaskSegmentType = level_set_util_internal::NodeMaskSegment<BoolLeafNodeType>;
2349 Операция — using NodeMaskSegmentPtrType = typename NodeMaskSegmentType::Ptr;
2350 Операция — using NodeMaskSegmentPtrVector = typename std::vector<NodeMaskSegmentPtrType>;
2351 Операция — using NodeMaskSegmentRawPtrVector = typename std::vector<NodeMaskSegmentType*>;
2355 Объявляет — const TreeType& tree = TreeAdapter<GridOrTreeType>::tree(volume);
2357 Объявляет — BoolTreeType topologyMask(tree, false, TopologyCopy());
2360 Вызывает tools::pruneInactive(topologyMask)
2362 Если (topologyMask.hasActiveTiles())
2363   Вызывает topologyMask.voxelizeActiveTiles()
2366 Объявляет — std::vector<BoolLeafNodeType*> leafnodes;
2367 Вызывает topologyMask.getNodes(leafnodes)
2369 Если (leafnodes.empty())
2369   Завершает вызов без значения
2374 Объявляет — std::unique_ptr<NodeMaskSegmentPtrVector[]> nodeSegmentArray( new NodeMaskSegmentPtrVector[leafnodes.size()]);
2377 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, leafnodes.size()), level_set_util_internal::SegmentNodeMask<BoolLeafNodeType>( leafnodes, nodeSegmentArray.get()))
2384 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, leafnodes.size()), level_set_util_internal::ConnectNodeMaskSegments<BoolTreeType, BoolLeafNodeType>( topologyMask, nodeSegmentArray.get()))
2388 Вызывает topologyMask.clear()
2390 Объявляет — size_t nodeSegmentCount = 0;
2391 Цикл — for (size_t n = 0, N = leafnodes.size(); n < N; ++n)
2392   Обновляет nodeSegmentCount операцией += с nodeSegmentArray[n].size()
2397 Объявляет — std::deque<NodeMaskSegmentRawPtrVector> nodeSegmentGroups;
2399 Объявляет — NodeMaskSegmentType* nextSegment = nodeSegmentArray[0][0].get();
2400 Цикл с условием — while (nextSegment)
2402   Вызывает nodeSegmentGroups.push_back(NodeMaskSegmentRawPtrVector())
2404   Объявляет — std::vector<NodeMaskSegmentType*>& segmentGroup = nodeSegmentGroups.back();
2405   Вызывает segmentGroup.reserve(nodeSegmentCount)
2407   Объявляет — std::deque<NodeMaskSegmentType*> segmentQueue;
2408   Вызывает segmentQueue.push_back(nextSegment)
2409   Записывает в nextSegment значение nullptr
2411   Цикл с условием — while (!segmentQueue.empty())
2413     Объявляет — NodeMaskSegmentType* segment = segmentQueue.back();
2414     Вызывает segmentQueue.pop_back()
2416     Если (segment->visited)
2416       Переходит к следующей итерации — continue;
2417     Записывает в segment->visited значение true
2419     Вызывает segmentGroup.push_back(segment)
2422     Объявляет — std::vector<NodeMaskSegmentType*>& connections = segment->connections;
2423     Цикл — for (size_t n = 0, N = connections.size(); n < N; ++n)
2424       Если (!connections[n]->visited)
2424         Вызывает segmentQueue.push_back(connections[n])
2429   Цикл — for (size_t n = 0, N = leafnodes.size(); n < N; ++n)
2430     Объявляет — NodeMaskSegmentPtrVector& nodeSegments = nodeSegmentArray[n];
2431     Цикл — for (size_t i = 0, I = nodeSegments.size(); i < I; ++i)
2432       Если (!nodeSegments[i]->visited)
2432         Записывает в nextSegment значение nodeSegments[i].get()
2439 Если (nodeSegmentGroups.size() == 1)
2441   Объявляет — BoolTreePtrType mask(new BoolTreeType(tree, false, TopologyCopy()));
2443   Вызывает tools::pruneInactive(*mask)
2445   Если (mask->hasActiveTiles())
2446     Вызывает mask->voxelizeActiveTiles()
2449   Вызывает masks.push_back( level_set_util_internal::GridOrTreeConstructor<GridOrTreeType>::constructMask( volume, mask))
2453 Иначе
2453   Если (nodeSegmentGroups.size() > 1)
2455     Цикл — for (size_t n = 0, N = nodeSegmentGroups.size(); n < N; ++n)
2457       Объявляет — NodeMaskSegmentRawPtrVector& segmentGroup = nodeSegmentGroups[n];
2459       Объявляет — level_set_util_internal::MaskSegmentGroup<BoolTreeType> op(segmentGroup);
2460       Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, segmentGroup.size()), op)
2462       Вызывает masks.push_back( level_set_util_internal::GridOrTreeConstructor<GridOrTreeType>::constructMask( volume, op.mask()))
2470 Если (masks.size() > 1)
2471   Объявляет — const size_t segmentCount = masks.size();
2473   Объявляет — std::unique_ptr<size_t[]> segmentOrderArray(new size_t[segmentCount]);
2474   Объявляет — std::unique_ptr<size_t[]> voxelCountArray(new size_t[segmentCount]);
2476   Цикл — for (size_t n = 0; n < segmentCount; ++n)
2477     Записывает в segmentOrderArray[n] значение n
2480   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, segmentCount), level_set_util_internal::ComputeActiveVoxelCount<BoolGridOrTreePtrType>( masks, voxelCountArray.get()))
2484   Объявляет — size_t *begin = segmentOrderArray.get();
2485   Вызывает tbb::parallel_sort(begin, begin + masks.size(), level_set_util_internal::GreaterCount( voxelCountArray.get()))
2488   Объявляет — std::vector<BoolGridOrTreePtrType> orderedMasks;
2489   Вызывает orderedMasks.reserve(masks.size())
2491   Цикл — for (size_t n = 0; n < segmentCount; ++n)
2492     Вызывает orderedMasks.push_back(masks[segmentOrderArray[n]])
2495   Вызывает masks.swap(orderedMasks)
```

<a id="sym-1872748"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::segmentActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2503 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::segmentActiveVoxels(const GridOrTreeType & volume,std::vector<typename GridOrTreeType::Ptr> & segments)
```

AST · строки 2503–2547

```
2506 Операция — using TreeType = typename TreeAdapter<GridOrTreeType>::TreeType;
2507 Операция — using TreePtrType = typename TreeType::Ptr;
2508 Операция — using BoolTreeType = typename TreeType::template ValueConverter<bool>::Type;
2509 Операция — using BoolTreePtrType = typename BoolTreeType::Ptr;
2511 Объявляет — const TreeType& inputTree = TreeAdapter<GridOrTreeType>::tree(volume);
2514 Объявляет — std::vector<BoolTreePtrType> maskSegmentArray;
2515 Вызывает extractActiveVoxelSegmentMasks(inputTree, maskSegmentArray)
2519 Объявляет — const size_t numSegments = std::max(size_t(1), maskSegmentArray.size());
2520 Объявляет — std::vector<TreePtrType> outputSegmentArray(numSegments);
2522 Если (maskSegmentArray.empty())
2525   Записывает в outputSegmentArray[0] значение TreePtrType(new TreeType(inputTree.background()))
2526 Иначе
2526   Если (numSegments == 1)
2528     Объявляет — TreePtrType segment(new TreeType(inputTree));
2531     Если (segment->leafCount() != inputTree.leafCount())
2532       Вызывает segment->topologyIntersection(*maskSegmentArray[0])
2534     Записывает в outputSegmentArray[0] значение segment
2535   Иначе
2536     Объявляет — const tbb::blocked_range<size_t> segmentRange(0, numSegments);
2537     Вызывает tbb::parallel_for(segmentRange, level_set_util_internal::MaskedCopy<TreeType>(inputTree, outputSegmentArray, maskSegmentArray))
2542 Перебор — for (auto& segment : outputSegmentArray)
2543   Вызывает segments.push_back( level_set_util_internal::GridOrTreeConstructor<GridOrTreeType>::construct( volume, segment))
```

<a id="sym-1872749"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::segmentSDF

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/LevelSetUtil.h, строка 2552 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::segmentSDF(const GridOrTreeType & volume,std::vector<typename GridOrTreeType::Ptr> & segments)
```

AST · строки 2552–2596

```
2554 Операция — using TreeType = typename TreeAdapter<GridOrTreeType>::TreeType;
2555 Операция — using TreePtrType = typename TreeType::Ptr;
2556 Операция — using BoolTreeType = typename TreeType::template ValueConverter<bool>::Type;
2557 Операция — using BoolTreePtrType = typename BoolTreeType::Ptr;
2559 Объявляет — const TreeType& inputTree = TreeAdapter<GridOrTreeType>::tree(volume);
2562 Объявляет — BoolTreePtrType mask = extractIsosurfaceMask(inputTree, lsutilGridZero<GridOrTreeType>());
2565 Объявляет — std::vector<BoolTreePtrType> maskSegmentArray;
2566 Вызывает extractActiveVoxelSegmentMasks(*mask, maskSegmentArray)
2568 Объявляет — const size_t numSegments = std::max(size_t(1), maskSegmentArray.size());
2569 Объявляет — std::vector<TreePtrType> outputSegmentArray(numSegments);
2571 Если (maskSegmentArray.empty())
2574   Записывает в outputSegmentArray[0] значение TreePtrType(new TreeType(inputTree.background()))
2575 Иначе
2576   Объявляет — const tbb::blocked_range<size_t> segmentRange(0, numSegments);
2579   Вызывает tbb::parallel_for(segmentRange, level_set_util_internal::ExpandNarrowbandMask<TreeType>(inputTree, maskSegmentArray))
2584   Вызывает tbb::parallel_for(segmentRange, level_set_util_internal::MaskedCopy<TreeType>( inputTree, outputSegmentArray, maskSegmentArray))
2587   Вызывает tbb::parallel_for(segmentRange, level_set_util_internal::FloodFillSign<TreeType>(inputTree, outputSegmentArray))
2591 Перебор — for (auto& segment : outputSegmentArray)
2592   Вызывает segments.push_back( level_set_util_internal::GridOrTreeConstructor<GridOrTreeType>::construct( volume, segment))
```

<a id="sym-1872750"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::interiorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Mask.h, строка 30 · prototype

```
GridType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::interiorMask(const GridType & grid,const double isovalue=0.0)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872755)

<a id="sym-1872751"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doLevelSetInteriorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Mask.h, строка 48 · function

```
std::enable_if<std::is_floating_point<typename GridType::ValueType>::value,typename mask_internal::Traits<GridType>::BoolGridPtrType>::type openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doLevelSetInteriorMask(const GridType & grid,const double isovalue)
```

AST · строки 48–58

```
50 Операция — using GridValueT = typename GridType::ValueType;
51 Операция — using MaskGridPtrT = typename mask_internal::Traits<GridType>::BoolGridPtrType;
54 Если (grid.getGridClass() == GRID_LEVEL_SET)
55   Возвращает tools::sdfInteriorMask(grid, static_cast<GridValueT>(isovalue))
57 Возвращает MaskGridPtrT{}
```

<a id="sym-1872752"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doLevelSetInteriorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Mask.h, строка 64 · function

```
std::enable_if<!std::is_floating_point<typename GridType::ValueType>::value,typename mask_internal::Traits<GridType>::BoolGridPtrType>::type openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doLevelSetInteriorMask(const GridType &,const double)
```

AST · строки 64–68

```
66 Операция — using MaskGridPtrT = typename mask_internal::Traits<GridType>::BoolGridPtrType;
67 Возвращает MaskGridPtrT{}
```

<a id="sym-1872753"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doInteriorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Mask.h, строка 73 · function

```
std::enable_if<mask_internal::Traits<GridType>::isBool,typename mask_internal::Traits<GridType>::BoolGridPtrType>::type openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doInteriorMask(const GridType & grid,const double)
```

Возвращает результат grid.deepCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–77

```
76 Возвращает grid.deepCopy()
```

<a id="sym-1872754"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doInteriorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Mask.h, строка 82 · function

```
std::enable_if<!(mask_internal::Traits<GridType>::isBool),typename mask_internal::Traits<GridType>::BoolGridPtrType>::type openvdb::OPENVDB_VERSION_NAME::tools::mask_internal::doInteriorMask(const GridType & grid,const double isovalue)
```

AST · строки 82–96

```
84 Операция — using MaskGridT = typename mask_internal::Traits<GridType>::BoolGridType;
87 Если (auto maskGridPtr = doLevelSetInteriorMask(grid, isovalue))
88   Возвращает maskGridPtr
92 Объявляет — auto maskGridPtr = MaskGridT::create(/*background=*/false);
93 Вызывает maskGridPtr->setTransform(grid.transform().copy())
94 Вызывает maskGridPtr->topologyUnion(grid)
95 Возвращает maskGridPtr
```

<a id="sym-1872755"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::interiorMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Mask.h, строка 105 · function

```
GridType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::interiorMask(const GridType & grid,const double isovalue)
```

Возвращает результат mask_internal::doInteriorMask с аргументами grid, isovalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает mask_internal::doInteriorMask(grid, isovalue)
```

<a id="sym-1872756"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 55 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge()
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1872757"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 58 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge(TreeType & tree,Steal)
```

AST · строки 58–59

```
59 Инициализирует — : mTree(&tree), mSteal(true)
59 Пустое тело функции.
```

<a id="sym-1872758"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 61 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge(typename TreeType::Ptr treePtr,Steal)
```

AST · строки 61–62

```
62 Инициализирует — : mTreePtr(treePtr), mTree(mTreePtr.get()), mSteal(true)
62 Пустое тело функции.
```

<a id="sym-1872759"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 69 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge(const TreeType & tree,DeepCopy,bool initialize=true)
```

AST · строки 69–73

```
70 Инициализирует — : mTree(&tree), mSteal(false)
72 Если (mTree && initialize)
72   Вызывает this->initializeMask()
```

<a id="sym-1872760"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 80 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::TreeToMerge(TreeType & tree,DeepCopy tag,bool initialize=true)
```

AST · строки 80–81

```
81 Инициализирует — : TreeToMerge(static_cast<const TreeType&>(tree), tag, initialize)
81 Пустое тело функции.
```

<a id="sym-1872761"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 86 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::reset(typename TreeType::Ptr treePtr,Steal)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872819)

Комментарий исходника

```
@brief Reset the non-const tree shared pointer. This is primarily
used to preserve the order of trees to merge in a container but have
the data in the tree be lazily loaded or resampled.
```

<a id="sym-1872762"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::treeToSteal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 89 · function

```
TreeType * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::treeToSteal()
```

AST · строки 89–89

```
89 Возвращает mSteal ? const_cast<TreeType*>(mTree) : nullptr
```

<a id="sym-1872763"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::treeToDeepCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 91 · function

```
const TreeType * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::treeToDeepCopy()
```

Выбирает возвращаемое выражение по условию mSteal. При истинном условии вычисляется nullptr, при ложном — mTree.

AST · строки 91–91

```
91 Возвращает mSteal ? nullptr : mTree
```

<a id="sym-1872764"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::rootPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 94 · prototype

```
const RootNodeType * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::rootPtr() const
```

Комментарий исходника

```
@brief Retrieve a const pointer to the root node.
```

<a id="sym-1872765"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 99 · prototype

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::probeConstNode(const Coord & ijk) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872821)

Комментарий исходника

```
@brief Return a pointer to the node of type @c NodeT that contains
voxel (x, y, z).  If no such node exists, return @c nullptr.
```

<a id="sym-1872766"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::pruneMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 102 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::pruneMask(Index level,const Coord & ijk)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872822)

Комментарий исходника

```
@brief Prune the mask and remove the node associated with this coord.
```

<a id="sym-1872767"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 108 · prototype

```
std::unique_ptr<NodeT> openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode(const Coord & ijk,const ValueType & value)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872823)

Комментарий исходника

```
@brief Return a pointer to the node of type @c NodeT that contains voxel (x, y, z).
If the tree is non-const, steal the node and replace it with the value provided.
If the tree is const, deep-copy the node and modify the mask tree to prune the node.
```

<a id="sym-1872768"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 115 · prototype

```
std::unique_ptr<NodeT> openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode(const Coord & ijk)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872824)

Комментарий исходника

```
@brief Return a pointer to the node of type @c NodeT that contains voxel (x, y, z).
If the tree is non-const, steal the node and replace it with an inactive
background-value tile.
If the tree is const, deep-copy the node and modify the mask tree to prune the node.
```

<a id="sym-1872769"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 120 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::addTile(const Coord & ijk,const ValueType & value,bool active)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872825)

Комментарий исходника

```
@brief Add a tile containing voxel (x, y, z) at the level of NodeT,
deleting the existing branch if necessary.
```

<a id="sym-1872770"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::initializeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 124 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::initializeMask()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872817)

Комментарий исходника

```
build a lightweight mask using a union of the const tree where leaf nodes
are converted into active tiles
```

<a id="sym-1872771"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::hasMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 127 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::hasMask() const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872818)

Комментарий исходника

```
returns true if mask has been initialized
```

<a id="sym-1872772"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 130 · function

```
MaskTreeType * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::mask()
```

Возвращает результат mMaskTree.ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает mMaskTree.ptr.get()
```

<a id="sym-1872773"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 131 · function

```
const MaskTreeType * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::mask() const
```

Возвращает результат mMaskTree.ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает mMaskTree.ptr.get()
```

<a id="sym-1872774"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::MaskPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 150 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::MaskPtr()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872775"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::~MaskPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 151 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::~MaskPtr()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872776"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::MaskPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 152 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::MaskPtr(MaskPtr && other)
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872777"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 153 · prototype

```
MaskPtr & openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::operator =(MaskPtr && other)
```

Явное объявление · строки 153–153

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1872778"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::MaskPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 154 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::MaskPtr(const MaskPtr & other)
```

AST · строки 154–155

```
155 Инициализирует — : ptr(bool(other.ptr) ? std::make_unique<MaskTreeType>(*other.ptr) : nullptr)
155 Пустое тело функции.
```

<a id="sym-1872779"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 156 · function

```
MaskPtr & openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskPtr::operator =(const MaskPtr & other)
```

Границы Ctags · строки 156–161

```
158 Если (bool(other.ptr))
158   Записывает в ptr значение std::make_unique<MaskTreeType>(*other.ptr)
159 Иначе
159   Вызывает ptr.reset()
160 Возвращает *this
```

<a id="sym-1872780"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::MaskUnionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 173 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::MaskUnionOp(const TreeT & tree)
```

AST · строки 173–173

```
173 Инициализирует — : mTree(tree)
173 Пустое тело функции.
```

<a id="sym-1872781"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 174 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()(RootT & root,size_t) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872826)

<a id="sym-1872782"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 176 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()(NodeT & node,size_t) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872828)

<a id="sym-1872783"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 177 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()(LeafT &,size_t) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–177

```
177 Возвращает false
```

<a id="sym-1872784"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 203 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp(TreeT & tree,TagT tag)
```

Передаёт управление mTreesToMerge.emplace_back с аргументами tree, tag. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает mTreesToMerge.emplace_back(tree, tag)
```

<a id="sym-1872785"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 208 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp(const TreeT & tree,DeepCopy tag)
```

Передаёт управление mTreesToMerge.emplace_back с аргументами tree, tag. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает mTreesToMerge.emplace_back(tree, tag)
```

<a id="sym-1872786"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 215 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp(TreesT & trees,TagT tag)
```

AST · строки 215–222

```
217 Перебор — for (auto* tree : trees)
218   Если (tree)
219     Вызывает mTreesToMerge.emplace_back(*tree, tag)
```

<a id="sym-1872787"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 227 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp(const std::vector<TreeToMerge<TreeT>> & trees)
```

AST · строки 227–228

```
228 Инициализирует — : mTreesToMerge(trees)
228 Пустое тело функции.
```

<a id="sym-1872788"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 233 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::CsgUnionOrIntersectionOp(const std::deque<TreeToMerge<TreeT>> & trees)
```

AST · строки 233–234

```
234 Инициализирует — : mTreesToMerge(trees.cbegin(), trees.cend())
234 Пустое тело функции.
```

<a id="sym-1872789"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 237 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::empty() const
```

Возвращает результат mTreesToMerge.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает mTreesToMerge.empty()
```

<a id="sym-1872790"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 240 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::size() const
```

Возвращает результат mTreesToMerge.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает mTreesToMerge.size()
```

<a id="sym-1872791"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::setPruneCancelledTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 243 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::setPruneCancelledTiles(bool doprune)
```

Выполняет присваивание mPruneCancelledTiles из doprune. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–243

```
243 Записывает в mPruneCancelledTiles значение doprune
```

<a id="sym-1872792"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 246 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()(RootT & root,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872840)

Комментарий исходника

```
Processes the root node. Required by the NodeManager
```

<a id="sym-1872793"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 250 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()(NodeT & node,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872844)

Комментарий исходника

```
Processes the internal nodes. Required by the NodeManager
```

<a id="sym-1872794"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 253 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()(LeafT & leaf,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872847)

Комментарий исходника

```
Processes the leaf nodes. Required by the NodeManager
```

<a id="sym-1872795"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 258 · prototype

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::background() const
```

Комментарий исходника

```
on processing the root node, the background value is stored, retrieve it
and check that the root node has already been processed
```

<a id="sym-1872796"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::CsgDifferenceOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 290 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::CsgDifferenceOp(TreeT & tree,TagT tag)
```

AST · строки 290–290

```
290 Инициализирует — : mTree(tree, tag)
290 Пустое тело функции.
```

<a id="sym-1872797"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::CsgDifferenceOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 294 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::CsgDifferenceOp(const TreeT & tree,DeepCopy tag)
```

AST · строки 294–294

```
294 Инициализирует — : mTree(tree, tag)
294 Пустое тело функции.
```

<a id="sym-1872798"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::CsgDifferenceOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 298 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::CsgDifferenceOp(TreeToMerge<TreeT> & tree)
```

AST · строки 298–298

```
298 Инициализирует — : mTree(tree)
298 Пустое тело функции.
```

<a id="sym-1872799"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::setPruneCancelledTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 301 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::setPruneCancelledTiles(bool doprune)
```

Выполняет присваивание mPruneCancelledTiles из doprune. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в mPruneCancelledTiles значение doprune
```

<a id="sym-1872800"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 304 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::size() const
```

AST · строки 304–304

```
304 Возвращает 1
```

<a id="sym-1872801"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 307 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()(RootT & root,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872849)

Комментарий исходника

```
Processes the root node. Required by the NodeManager
```

<a id="sym-1872802"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 311 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()(NodeT & node,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872851)

Комментарий исходника

```
Processes the internal nodes. Required by the NodeManager
```

<a id="sym-1872803"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 314 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()(LeafT & leaf,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872852)

Комментарий исходника

```
Processes the leaf nodes. Required by the NodeManager
```

<a id="sym-1872804"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 319 · prototype

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::background() const
```

Комментарий исходника

```
on processing the root node, the background values are stored, retrieve them
and check that the root nodes have already been processed
```

<a id="sym-1872805"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::otherBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 320 · prototype

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::otherBackground() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1872806"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 344 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp(TreeT & tree,TagT tag)
```

Передаёт управление mTreesToMerge.emplace_back с аргументами tree, tag. Сам вызов записан как отдельная инструкция.

AST · строки 344–344

```
344 Вызывает mTreesToMerge.emplace_back(tree, tag)
```

<a id="sym-1872807"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 348 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp(const TreeT & tree,DeepCopy tag)
```

Передаёт управление mTreesToMerge.emplace_back с аргументами tree, tag. Сам вызов записан как отдельная инструкция.

AST · строки 348–348

```
348 Вызывает mTreesToMerge.emplace_back(tree, tag)
```

<a id="sym-1872808"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 354 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp(TreesT & trees,TagT tag)
```

AST · строки 354–361

```
356 Перебор — for (auto* tree : trees)
357   Если (tree)
358     Вызывает mTreesToMerge.emplace_back(*tree, tag)
```

<a id="sym-1872809"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 366 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp(const std::vector<TreeToMerge<TreeT>> & trees)
```

AST · строки 366–367

```
367 Инициализирует — : mTreesToMerge(trees)
367 Пустое тело функции.
```

<a id="sym-1872810"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 372 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::SumMergeOp(const std::deque<TreeToMerge<TreeT>> & trees)
```

AST · строки 372–373

```
373 Инициализирует — : mTreesToMerge(trees.cbegin(), trees.cend())
373 Пустое тело функции.
```

<a id="sym-1872811"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 376 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::empty() const
```

Возвращает результат mTreesToMerge.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–376

```
376 Возвращает mTreesToMerge.empty()
```

<a id="sym-1872812"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 379 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::size() const
```

Возвращает результат mTreesToMerge.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает mTreesToMerge.size()
```

<a id="sym-1872813"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 382 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()(RootT & root,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872855)

Комментарий исходника

```
Processes the root node. Required by the NodeManager
```

<a id="sym-1872814"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 386 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()(NodeT & node,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872857)

Комментарий исходника

```
Processes the internal nodes. Required by the NodeManager
```

<a id="sym-1872815"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 389 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()(LeafT & leaf,size_t idx) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872858)

Комментарий исходника

```
Processes the leaf nodes. Required by the NodeManager
```

<a id="sym-1872816"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 394 · prototype

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::background() const
```

Комментарий исходника

```
on processing the root node, the background value is stored, retrieve it
and check that the root node has already been processed
```

<a id="sym-1872817"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::initializeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 405 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::initializeMask()
```

AST · строки 405–412

```
407 Если (mSteal)
407   Завершает вызов без значения
408 Вызывает mMaskTree.ptr.reset(new MaskTreeType)
409 Объявляет — MaskUnionOp op(*mTree);
410 Объявляет — tree::DynamicNodeManager<MaskTreeType, MaskTreeType::RootNodeType::LEVEL-1> manager(*this->mask());
411 Вызывает manager.foreachTopDown(op)
```

<a id="sym-1872818"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::hasMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 415 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::hasMask() const
```

Возвращает результат bool с аргументами mMaskTree.ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает bool(mMaskTree.ptr)
```

<a id="sym-1872819"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 421 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::reset(typename TreeType::Ptr treePtr,Steal)
```

AST · строки 421–429

```
423 Если (!treePtr)
424   Вызывает OPENVDB_THROW(RuntimeError, "Cannot reset with empty Tree shared pointer.")
426 Записывает в mSteal значение true
427 Записывает в mTreePtr значение treePtr
428 Записывает в mTree значение mTreePtr.get()
```

<a id="sym-1872820"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::rootPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 433 · function

```
const typename TreeToMerge<TreeT>::RootNodeType * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::rootPtr() const
```

AST · строки 433–436

```
435 Возвращает &mTree->root()
```

<a id="sym-1872821"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::probeConstNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 441 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::probeConstNode(const Coord & ijk) const
```

AST · строки 441–446

```
444 Если (!mSteal && !this->mask()->isValueOn(ijk))
444   Возвращает nullptr
445 Возвращает mTree->template probeConstNode<NodeT>(ijk)
```

<a id="sym-1872822"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::pruneMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 450 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::pruneMask(Index level,const Coord & ijk)
```

AST · строки 450–456

```
452 Если (!mSteal)
453   Вызывает OPENVDB_ASSERT(this->hasMask())
454   Вызывает this->mask()->addTile(level, ijk, false, false)
```

<a id="sym-1872823"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 461 · function

```
std::unique_ptr<NodeT> openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode(const Coord & ijk,const ValueType & value)
```

AST · строки 461–477

```
463 Если (mSteal)
464   Объявляет — TreeType* tree = const_cast<TreeType*>(mTree);
465   Возвращает std::unique_ptr<NodeT>( tree->root().template stealNode<NodeT>(ijk, value, false) )
468 Иначе
469   Объявляет — auto* child = this->probeConstNode<NodeT>(ijk);
470   Если (child)
471     Объявляет — auto result = std::make_unique<NodeT>(*child);
472     Вызывает this->pruneMask(NodeT::LEVEL+1, ijk)
473     Возвращает result
476 Возвращает std::unique_ptr<NodeT>()
```

<a id="sym-1872824"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 482 · function

```
std::unique_ptr<NodeT> openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::stealOrDeepCopyNode(const Coord & ijk)
```

AST · строки 482–485

```
484 Возвращает this->stealOrDeepCopyNode<NodeT>(ijk, mTree->root().background())
```

<a id="sym-1872825"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::addTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 490 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::addTile(const Coord & ijk,const ValueType & value,bool active)
```

AST · строки 490–506

```
493 Если (NodeT::LEVEL == 0)
493   Завершает вызов без значения
495 Если (mSteal)
496   Объявляет — TreeType* tree = const_cast<TreeType*>(mTree);
497   Объявляет — auto* node = tree->template probeNode<NodeT>(ijk);
498   Если (node)
499     Объявляет — const Index pos = NodeT::coordToOffset(ijk);
500     Вызывает node->addTile(pos, value, active)
502 Иначе
503   Объявляет — auto* node = mTree->template probeConstNode<NodeT>(ijk);
504   Если (node)
504     Вызывает this->pruneMask(NodeT::LEVEL, ijk)
```

<a id="sym-1872826"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 513 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()(RootT & root,size_t) const
```

Границы Ctags · строки 513–543

```
515 Операция — using ChildT = typename RootT::ChildNodeType;
517 Объявляет — const Index count = mTree.root().childCount();
519 Объявляет — std::vector<std::unique_ptr<ChildT>> children(count);
523 Вызывает tbb::parallel_for( tbb::blocked_range<Index>(0, count), [&](tbb::blocked_range<Index>& range) { for (Index i = range.begin(); i < range.end(); i++) { children[i] = std::make_unique<ChildT>(Coord::max(), true, true); } } )
535 Объявляет — size_t i = 0;
536 Цикл — for (auto iter = mTree.root().cbeginChildOn(); iter; ++iter)
537   Вызывает children[i]->setOrigin(iter->origin())
538   Вызывает root.addChild(children[i].release())
539   Операция — i++
542 Возвращает true
```

<a id="sym-1872827"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()::__anonaa0daeb80102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 526 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()::__anonaa0daeb80102(tbb::blocked_range<Index>& range)
```

Лямбда AST · строки 526–530

```
525 Захват лямбды — [&]
527 Цикл — for (Index i = range.begin(); i < range.end(); i++)
528   Записывает в children[i] значение std::make_unique<ChildT>(Coord::max(), true, true)
```

<a id="sym-1872828"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 547 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::TreeToMerge::MaskUnionOp::operator ()(NodeT & node,size_t) const
```

Границы Ctags · строки 547–568

```
549 Операция — using ChildT = typename NodeT::ChildNodeType;
551 Объявляет — const auto* otherNode = mTree.template probeConstNode<NodeT>(node.origin());
552 Если (!otherNode)
552   Возвращает false
556 Если (NodeT::LEVEL == 1)
557   Цикл — for (auto iter = otherNode->cbeginChildOn(); iter; ++iter)
558     Вызывает node.addTile(iter.pos(), true, true)
560 Иначе
561   Цикл — for (auto iter = otherNode->cbeginChildOn(); iter; ++iter)
562     Объявляет — auto* child = new ChildT(iter->origin(), true, true);
563     Вызывает node.addChild(child)
567 Возвращает true
```

<a id="sym-1872829"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::allocateAndFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 581 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::allocateAndFill(BufferT & buffer,const ValueT & background)
```

AST · строки 581–589

```
583 Если (buffer.empty())
584   Если (!buffer.isOutOfCore())
585     Вызывает buffer.allocate()
586     Вызывает buffer.fill(background)
```

<a id="sym-1872830"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::isPartiallyConstructed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 591 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::isPartiallyConstructed(const BufferT & buffer)
```

AST · строки 591–594

```
593 Возвращает !buffer.isOutOfCore() && buffer.empty()
```

<a id="sym-1872831"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::allocateAndFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 601 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::allocateAndFill(BufferT &,const bool &)
```

AST · строки 601–601

```
601 Пустое тело функции.
```

<a id="sym-1872832"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::isPartiallyConstructed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 602 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::UnallocatedBuffer::isPartiallyConstructed(const BufferT &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 602–602

```
602 Возвращает false
```

<a id="sym-1872833"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::Dispatch::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 612 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::Dispatch::run(NodeT & node,OpT & op)
```

AST · строки 612–642

```
614 Операция — using NonConstChildT = typename NodeT::ChildNodeType;
615 Операция — using ChildT = typename CopyConstness<NodeT, NonConstChildT>::Type;
619 Объявляет — Index32 childCount = node.childCount();
620 Если (childCount > 0)
621   Вызывает op(node, size_t(0))
624   Объявляет — std::vector<ChildT*> children;
625   Вызывает children.reserve(childCount)
626   Цикл — for (auto iter = node.beginChildOn(); iter; ++iter)
627     Вызывает children.push_back(&(*iter))
631   Вызывает tbb::parallel_for( tbb::blocked_range<Index32>(0, childCount), [&](tbb::blocked_range<Index32>& range) { for (Index32 n = range.begin(); n < range.end(); n++) { DepthFirstNodeVisitor<ChildT>::visit(*children[n], op); } } )
639 Иначе
640   Вызывает DepthFirstNodeVisitor<NodeT>::visit(node, op)
```

<a id="sym-1872834"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::Dispatch::run::__anonaa0daeb80202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 633 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::Dispatch::run::__anonaa0daeb80202(tbb::blocked_range<Index32>& range)
```

Лямбда AST · строки 633–637

```
633 Захват лямбды — [&]
634 Цикл — for (Index32 n = range.begin(); n < range.end(); n++)
635   Вызывает DepthFirstNodeVisitor<ChildT>::visit(*children[n], op)
```

<a id="sym-1872835"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::Dispatch::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 650 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::Dispatch::run(NodeT & node,OpT & op)
```

AST · строки 650–653

```
652 Вызывает DepthFirstNodeVisitor<NodeT>::visit(node, op)
```

<a id="sym-1872836"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::ApplyTileSumToNodeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 665 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::ApplyTileSumToNodeOp(const ValueT & value,const bool active)
```

AST · строки 665–666

```
665 Инициализирует — : mValue(value), mActive(active)
666 Пустое тело функции.
```

<a id="sym-1872837"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 669 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::operator ()(NodeT & node,size_t) const
```

AST · строки 669–679

```
675 Цикл — for (auto iter = node.beginValueAll(); iter; ++iter)
676   Вызывает iter.setValue(mValue + *iter)
678 Если (mActive)
678   Вызывает node.setValuesOn()
```

<a id="sym-1872838"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 681 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 681–691

```
683 Объявляет — auto* data = leaf.buffer().data();
685 Если (mValue != zeroVal<ValueT>())
686   Цикл — for (Index i = 0; i < LeafT::SIZE; ++i)
687     Обновляет data[i] операцией += с mValue
690 Если (mActive)
690   Вызывает leaf.setValuesOn()
```

<a id="sym-1872839"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 694 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::merge_internal::ApplyTileSumToNodeOp::run(NodeT & node)
```

AST · строки 694–697

```
696 Вызывает Dispatch<NodeT::LEVEL>::run(node, *this)
```

<a id="sym-1872840"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 715 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()(RootT & root,size_t) const
```

AST · строки 715–894

```
717 Объявляет — const bool Intersect = !Union;
719 Если (this->empty())
719   Возвращает false
722 Если (!mBackground)
722   Записывает в mBackground значение &root.background()
725 Объявляет — auto keyExistsInRoot = [&](const Coord& key) -> bool { return root.getValueDepth(key) > -1; };
731 Объявляет — auto keyExistsInAllTrees = [&](const Coord& key) -> bool { for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge) { const auto* mergeRoot = mergeTree.rootPtr(); if (!mergeRoot) return false; if (mergeRoot->getValueDepth(key) == -1) return false; } return true; };
742 Вызывает root.eraseBackgroundTiles()
745 Если (Intersect)
747   Объявляет — std::vector<Coord> toDelete;
748   Цикл — for (auto valueIter = root.cbeginValueAll(); valueIter; ++valueIter)
749     Объявляет — const Coord& key = valueIter.getCoord();
750     Если (!keyExistsInAllTrees(key))
750       Вызывает toDelete.push_back(key)
753   Цикл — for (auto childIter = root.cbeginChildOn(); childIter; ++childIter)
754     Объявляет — const Coord& key = childIter.getCoord();
755     Если (!keyExistsInAllTrees(key))
755       Вызывает toDelete.push_back(key)
759   Перебор — for (Coord& key : toDelete)
759     Вызывает root.addTile(key, *mBackground, false)
760   Вызывает root.eraseBackgroundTiles()
766 Объявляет — constexpr uint8_t ACTIVE_TILE = 0x1;
767 Объявляет — constexpr uint8_t INSIDE_TILE = 0x2;
768 Объявляет — constexpr uint8_t OUTSIDE_TILE = 0x4;
770 Объявляет — constexpr uint8_t INSIDE_STATE = Union ? INSIDE_TILE : OUTSIDE_TILE;
771 Объявляет — constexpr uint8_t OUTSIDE_STATE = Union ? OUTSIDE_TILE : INSIDE_TILE;
773 Объявляет — const ValueT insideBackground = Union ? -this->background() : this->background();
774 Объявляет — const ValueT outsideBackground = -insideBackground;
776 Объявляет — auto getTileFlag = [&](auto& valueIter) -> uint8_t { uint8_t flag(0); const ValueT& value = valueIter.getValue(); if (value < zeroVal<ValueT>()) flag |= INSIDE_TILE; else if (value > zeroVal<ValueT>()) flag |= OUTSIDE_TILE; if (valueIter.isValueOn()) flag |= ACTIVE_TILE; return flag; };
786 Объявляет — std::unordered_map<Coord, /*flags*/uint8_t> tiles;
788 Если (root.getTableSize() > 0)
789   Цикл — for (auto valueIter = root.cbeginValueAll(); valueIter; ++valueIter)
790     Объявляет — const Coord& key = valueIter.getCoord();
791     Вызывает tiles.insert({key, getTileFlag(valueIter)})
797 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
798   Объявляет — const auto* mergeRoot = mergeTree.rootPtr();
799   Если (!mergeRoot)
799     Переходит к следующей итерации — continue;
800   Цикл — for (auto valueIter = mergeRoot->cbeginValueAll(); valueIter; ++valueIter)
801     Объявляет — const Coord& key = valueIter.getCoord();
802     Объявляет — auto it = tiles.find(key);
803     Если (it == tiles.end())
805       Вызывает tiles.insert({key, getTileFlag(valueIter)})
806     Иначе
808       Объявляет — const uint8_t flag = it->second;
809       Если (flag & OUTSIDE_STATE)
810         Объявляет — const uint8_t newFlag = getTileFlag(valueIter);
811         Если (newFlag & INSIDE_STATE)
812           Записывает в it->second значение newFlag
821 Перебор — for (auto it : tiles)
822   Объявляет — const uint8_t flag = it.second;
823   Если (flag & INSIDE_STATE)
824     Объявляет — const Coord& key = it.first;
825     Объявляет — const bool state = flag & ACTIVE_TILE;
827     Если (Union || keyExistsInRoot(key))
828       Вызывает root.addTile(key, insideBackground, state)
833 Объявляет — std::unordered_set<Coord> children;
835 Если (root.getTableSize() > 0)
836   Цикл — for (auto childIter = root.cbeginChildOn(); childIter; ++childIter)
837     Объявляет — const Coord& key = childIter.getCoord();
838     Вызывает children.insert(key)
842 Объявляет — bool continueRecurse = false;
847 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
848   Объявляет — const auto* mergeRoot = mergeTree.rootPtr();
849   Если (!mergeRoot)
849     Переходит к следующей итерации — continue;
850   Цикл — for (auto childIter = mergeRoot->cbeginChildOn(); childIter; ++childIter)
851     Объявляет — const Coord& key = childIter.getCoord();
854     Если (Intersect && !keyExistsInRoot(key))
854       Переходит к следующей итерации — continue;
857     Если (children.count(key))
858       Записывает в continueRecurse значение true
859       Переходит к следующей итерации — continue;
863     Объявляет — auto it = tiles.find(key);
864     Если (it != tiles.end() && it->second == INSIDE_STATE)
864       Переходит к следующей итерации — continue;
866     Объявляет — auto childPtr = mergeTree.template stealOrDeepCopyNode<typename RootT::ChildNodeType>(key);
867     Вызывает childPtr->resetBackground(mergeRoot->background(), root.background())
868     Если (childPtr)
868       Вызывает root.addChild(childPtr.release())
870     Вызывает children.insert(key)
876 Перебор — for (auto it : tiles)
877   Объявляет — const uint8_t flag = it.second;
878   Если (flag & OUTSIDE_STATE)
879     Объявляет — const Coord& key = it.first;
880     Если (!children.count(key))
881       Объявляет — const bool state = flag & ACTIVE_TILE;
883       Если (Union || keyExistsInRoot(key))
884         Вызывает root.addTile(key, outsideBackground, state)
891 Вызывает root.eraseBackgroundTiles()
893 Возвращает continueRecurse
```

<a id="sym-1872841"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 726 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80302(const Coord& key)
```

Лямбда AST · строки 726–728

```
725 Захват лямбды — [&]
727 Возвращает root.getValueDepth(key) > -1
```

<a id="sym-1872842"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 732 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80402(const Coord& key)
```

Лямбда AST · строки 732–739

```
731 Захват лямбды — [&]
733 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
734   Объявляет — const auto* mergeRoot = mergeTree.rootPtr();
735   Если (!mergeRoot)
735     Возвращает false
736   Если (mergeRoot->getValueDepth(key) == -1)
736     Возвращает false
738 Возвращает true
```

<a id="sym-1872843"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 777 · function

```
uint8_t openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80502(auto& valueIter)
```

Лямбда AST · строки 777–784

```
776 Захват лямбды — [&]
778 Объявляет — uint8_t flag(0);
779 Объявляет — const ValueT& value = valueIter.getValue();
780 Если (value < zeroVal<ValueT>())
780   Обновляет flag операцией |= с INSIDE_TILE
781 Иначе
781   Если (value > zeroVal<ValueT>())
781     Обновляет flag операцией |= с OUTSIDE_TILE
782 Если (valueIter.isValueOn())
782   Обновляет flag операцией |= с ACTIVE_TILE
783 Возвращает flag
```

<a id="sym-1872844"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 898 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()(NodeT & node,size_t) const
```

AST · строки 898–976

```
900 Операция — using NonConstNodeT = typename std::remove_const<NodeT>::type;
902 Если (this->empty())
902   Возвращает false
904 Объявляет — const ValueT insideBackground = Union ? -this->background() : this->background();
905 Объявляет — const ValueT outsideBackground = -insideBackground;
907 Операция — using NodeMaskT = typename NodeT::NodeMaskType;
910 Объявляет — NodeMaskT validTile;
911 Объявляет — NodeMaskT invalidTile;
913 Объявляет — auto isValid = [](const ValueT& value) { return Union ? value < zeroVal<ValueT>() : value > zeroVal<ValueT>(); };
918 Объявляет — auto isInvalid = [](const ValueT& value) { return Union ? value > zeroVal<ValueT>() : value < zeroVal<ValueT>(); };
923 Цикл — for (auto iter = node.cbeginValueAll(); iter; ++iter)
924   Если (isValid(iter.getValue()))
925     Вызывает validTile.setOn(iter.pos())
926   Иначе
926     Если (isInvalid(iter.getValue()))
927       Вызывает invalidTile.setOn(iter.pos())
931 Объявляет — bool continueRecurse = false;
933 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
935   Объявляет — auto* mergeNode = mergeTree.template probeConstNode<NonConstNodeT>(node.origin());
937   Если (!mergeNode)
937     Переходит к следующей итерации — continue;
941   Цикл — for (auto iter = mergeNode->cbeginValueAll(); iter; ++iter)
942     Объявляет — Index pos = iter.pos();
944     Если (validTile.isOn(pos))
944       Переходит к следующей итерации — continue;
946     Если (isValid(iter.getValue()))
947       Вызывает node.addTile(pos, insideBackground, iter.isValueOn())
948       Вызывает validTile.setOn(pos)
954   Цикл — for (auto iter = mergeNode->cbeginChildOn(); iter; ++iter)
955     Объявляет — Index pos = iter.pos();
956     Объявляет — const Coord& ijk = iter.getCoord();
958     Если (validTile.isOn(pos))
959       Вызывает mergeTree.template addTile<NonConstNodeT>(ijk, outsideBackground, false)
960     Иначе
960       Если (invalidTile.isOn(pos))
961         Объявляет — auto childPtr = mergeTree.template stealOrDeepCopyNode<typename NodeT::ChildNodeType>(ijk);
962         Если (childPtr)
963           Вызывает childPtr->resetBackground(mergeTree.rootPtr()->background(), this->background())
964           Вызывает node.addChild(childPtr.release())
966         Вызывает invalidTile.setOff(pos)
967       Иначе
970         Записывает в continueRecurse значение true
975 Возвращает continueRecurse
```

<a id="sym-1872845"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 914 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80602(const ValueT& value)
```

Лямбда AST · строки 914–916

```
913 Захват лямбды — []
915 Возвращает Union ? value < zeroVal<ValueT>() : value > zeroVal<ValueT>()
```

<a id="sym-1872846"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 919 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()::__anonaa0daeb80702(const ValueT& value)
```

Лямбда AST · строки 919–921

```
918 Захват лямбды — []
920 Возвращает Union ? value > zeroVal<ValueT>() : value < zeroVal<ValueT>()
```

<a id="sym-1872847"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 979 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 979–1039

```
981 Операция — using LeafT = typename TreeT::LeafNodeType;
982 Операция — using ValueT = typename LeafT::ValueType;
983 Операция — using BufferT = typename LeafT::Buffer;
985 Если (this->empty())
985   Возвращает false
987 Объявляет — const ValueT background = Union ? this->background() : -this->background();
992 Вызывает merge_internal::UnallocatedBuffer<BufferT, ValueT>::allocateAndFill( leaf.buffer(), background)
995 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
996   Объявляет — const LeafT* mergeLeaf = mergeTree.template probeConstNode<LeafT>(leaf.origin());
997   Если (!mergeLeaf)
997     Переходит к следующей итерации — continue;
1000   Если (merge_internal::UnallocatedBuffer<BufferT, ValueT>::isPartiallyConstructed( mergeLeaf->buffer()))
1002     Переходит к следующей итерации — continue;
1005   Если (mPruneCancelledTiles)
1006     Объявляет — bool allnegequal = true;
1007     Цикл — for (Index i = 0 ; i < LeafT::SIZE; i++)
1008       Объявляет — const ValueT& newValue = mergeLeaf->getValue(i);
1009       Объявляет — const ValueT& oldValue = leaf.getValue(i);
1010       Обновляет allnegequal операцией &= с oldValue == math::negative(newValue)
1011       Объявляет — const bool doMerge = Union ? newValue < oldValue : newValue > oldValue;
1012       Если (doMerge)
1013         Вызывает leaf.setValueOnly(i, newValue)
1014         Вызывает leaf.setActiveState(i, mergeLeaf->isValueOn(i))
1017     Если (allnegequal)
1021       Если (Union)
1021         Вызывает leaf.fill(math::negative(this->background()), false)
1022       Иначе
1022         Вызывает leaf.fill(this->background(), false)
1025   Иначе
1026     Цикл — for (Index i = 0 ; i < LeafT::SIZE; i++)
1027       Объявляет — const ValueT& newValue = mergeLeaf->getValue(i);
1028       Объявляет — const ValueT& oldValue = leaf.getValue(i);
1029       Объявляет — const bool doMerge = Union ? newValue < oldValue : newValue > oldValue;
1030       Если (doMerge)
1031         Вызывает leaf.setValueOnly(i, newValue)
1032         Вызывает leaf.setActiveState(i, mergeLeaf->isValueOn(i))
1038 Возвращает false
```

<a id="sym-1872848"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1043 · function

```
const typename CsgUnionOrIntersectionOp<TreeT,Union>::ValueT & openvdb::OPENVDB_VERSION_NAME::tools::CsgUnionOrIntersectionOp::background() const
```

AST · строки 1043–1048

```
1046 Вызывает OPENVDB_ASSERT(mBackground)
1047 Возвращает *mBackground
```

<a id="sym-1872849"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1055 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()(RootT & root,size_t) const
```

AST · строки 1055–1138

```
1058 Если (!mBackground)
1058   Записывает в mBackground значение &root.background()
1059 Если (!mOtherBackground)
1059   Записывает в mOtherBackground значение &mTree.rootPtr()->background()
1064 Объявляет — constexpr uint8_t ACTIVE_TILE = 0x1;
1065 Объявляет — constexpr uint8_t INSIDE_TILE = 0x2;
1066 Объявляет — constexpr uint8_t CHILD = 0x4;
1068 Объявляет — auto getTileFlag = [&](auto& valueIter) -> uint8_t { uint8_t flag(0); const ValueT& value = valueIter.getValue(); if (value < zeroVal<ValueT>()) flag |= INSIDE_TILE; if (valueIter.isValueOn()) flag |= ACTIVE_TILE; return flag; };
1078 Вызывает root.eraseBackgroundTiles()
1080 Объявляет — std::unordered_map<Coord, /*flags*/uint8_t> flags;
1082 Если (root.getTableSize() > 0)
1083   Цикл — for (auto valueIter = root.cbeginValueAll(); valueIter; ++valueIter)
1084     Объявляет — const Coord& key = valueIter.getCoord();
1085     Объявляет — const uint8_t flag = getTileFlag(valueIter);
1086     Если (flag & INSIDE_TILE)
1087       Вызывает flags.insert({key, getTileFlag(valueIter)})
1091   Цикл — for (auto childIter = root.cbeginChildOn(); childIter; ++childIter)
1092     Объявляет — const Coord& key = childIter.getCoord();
1093     Вызывает flags.insert({key, CHILD})
1097 Объявляет — bool continueRecurse = false;
1099 Объявляет — const auto* mergeRoot = mTree.rootPtr();
1101 Если (mergeRoot)
1102   Цикл — for (auto valueIter = mergeRoot->cbeginValueAll(); valueIter; ++valueIter)
1103     Объявляет — const Coord& key = valueIter.getCoord();
1104     Объявляет — const uint8_t flag = getTileFlag(valueIter);
1105     Если (flag & INSIDE_TILE)
1106       Объявляет — auto it = flags.find(key);
1107       Если (it != flags.end())
1108         Объявляет — const bool state = flag & ACTIVE_TILE;
1109         Вызывает root.addTile(key, this->background(), state)
1114   Цикл — for (auto childIter = mergeRoot->cbeginChildOn(); childIter; ++childIter)
1115     Объявляет — const Coord& key = childIter.getCoord();
1116     Объявляет — auto it = flags.find(key);
1117     Если (it != flags.end())
1118       Объявляет — const uint8_t otherFlag = it->second;
1119       Если (otherFlag & CHILD)
1121         Записывает в continueRecurse значение true
1122       Иначе
1122         Если (otherFlag & INSIDE_TILE)
1123           Объявляет — auto childPtr = mTree.template stealOrDeepCopyNode<typename RootT::ChildNodeType>(key);
1124           Если (childPtr)
1125             Вызывает childPtr->resetBackground(this->otherBackground(), this->background())
1126             Вызывает childPtr->negate()
1127             Вызывает root.addChild(childPtr.release())
1135 Вызывает root.eraseBackgroundTiles()
1137 Возвращает continueRecurse
```

<a id="sym-1872850"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()::__anonaa0daeb80802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1069 · function

```
uint8_t openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()::__anonaa0daeb80802(auto& valueIter)
```

Лямбда AST · строки 1069–1075

```
1068 Захват лямбды — [&]
1070 Объявляет — uint8_t flag(0);
1071 Объявляет — const ValueT& value = valueIter.getValue();
1072 Если (value < zeroVal<ValueT>())
1072   Обновляет flag операцией |= с INSIDE_TILE
1073 Если (valueIter.isValueOn())
1073   Обновляет flag операцией |= с ACTIVE_TILE
1074 Возвращает flag
```

<a id="sym-1872851"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1142 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()(NodeT & node,size_t) const
```

AST · строки 1142–1194

```
1144 Операция — using NonConstNodeT = typename std::remove_const<NodeT>::type;
1146 Операция — using NodeMaskT = typename NodeT::NodeMaskType;
1150 Объявляет — NodeMaskT insideTile;
1151 Цикл — for (auto iter = node.cbeginValueAll(); iter; ++iter)
1152   Если (iter.getValue() < zeroVal<ValueT>())
1153     Вызывает insideTile.setOn(iter.pos())
1157 Объявляет — bool continueRecurse = false;
1159 Объявляет — auto* mergeNode = mTree.template probeConstNode<NonConstNodeT>(node.origin());
1161 Если (!mergeNode)
1161   Возвращает continueRecurse
1165 Цикл — for (auto iter = mergeNode->cbeginValueAll(); iter; ++iter)
1166   Объявляет — Index pos = iter.pos();
1167   Если (iter.getValue() < zeroVal<ValueT>())
1168     Если (insideTile.isOn(pos) || node.isChildMaskOn(pos))
1169       Вызывает node.addTile(pos, this->background(), iter.isValueOn())
1176 Цикл — for (auto iter = mergeNode->cbeginChildOn(); iter; ++iter)
1177   Объявляет — Index pos = iter.pos();
1178   Объявляет — const Coord& ijk = iter.getCoord();
1179   Если (insideTile.isOn(pos))
1180     Объявляет — auto childPtr = mTree.template stealOrDeepCopyNode<typename NodeT::ChildNodeType>(ijk);
1181     Если (childPtr)
1182       Вызывает childPtr->resetBackground(this->otherBackground(), this->background())
1183       Вызывает childPtr->negate()
1184       Вызывает node.addChild(childPtr.release())
1186   Иначе
1186     Если (node.isChildMaskOn(pos))
1189       Записывает в continueRecurse значение true
1193 Возвращает continueRecurse
```

<a id="sym-1872852"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1197 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 1197–1251

```
1199 Операция — using LeafT = typename TreeT::LeafNodeType;
1200 Операция — using ValueT = typename LeafT::ValueType;
1201 Операция — using BufferT = typename LeafT::Buffer;
1206 Вызывает merge_internal::UnallocatedBuffer<BufferT, ValueT>::allocateAndFill( leaf.buffer(), this->background())
1209 Объявляет — const LeafT* mergeLeaf = mTree.template probeConstNode<LeafT>(leaf.origin());
1210 Если (!mergeLeaf)
1210   Возвращает false
1215 Если (merge_internal::UnallocatedBuffer<BufferT, ValueT>::isPartiallyConstructed( mergeLeaf->buffer()))
1217   Возвращает false
1220 Если (mPruneCancelledTiles)
1221   Объявляет — bool allequal = true;
1222   Цикл — for (Index i = 0 ; i < LeafT::SIZE; i++)
1223     Объявляет — const ValueT& aValue = leaf.getValue(i);
1224     Объявляет — ValueT bValue = mergeLeaf->getValue(i);
1225     Обновляет allequal операцией &= с aValue == bValue
1226     Записывает в bValue значение math::negative(bValue)
1227     Если (aValue < bValue)
1228       Вызывает leaf.setValueOnly(i, bValue)
1229       Вызывает leaf.setActiveState(i, mergeLeaf->isValueOn(i))
1232   Если (allequal)
1236     Вызывает leaf.fill(background(), false)
1238 Иначе
1239   Цикл — for (Index i = 0 ; i < LeafT::SIZE; i++)
1240     Объявляет — const ValueT& aValue = leaf.getValue(i);
1241     Объявляет — ValueT bValue = mergeLeaf->getValue(i);
1242     Записывает в bValue значение math::negative(bValue)
1243     Если (aValue < bValue)
1244       Вызывает leaf.setValueOnly(i, bValue)
1245       Вызывает leaf.setActiveState(i, mergeLeaf->isValueOn(i))
1250 Возвращает false
```

<a id="sym-1872853"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1255 · function

```
const typename CsgDifferenceOp<TreeT>::ValueT & openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::background() const
```

AST · строки 1255–1260

```
1258 Вызывает OPENVDB_ASSERT(mBackground)
1259 Возвращает *mBackground
```

<a id="sym-1872854"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::otherBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1264 · function

```
const typename CsgDifferenceOp<TreeT>::ValueT & openvdb::OPENVDB_VERSION_NAME::tools::CsgDifferenceOp::otherBackground() const
```

AST · строки 1264–1269

```
1267 Вызывает OPENVDB_ASSERT(mOtherBackground)
1268 Возвращает *mOtherBackground
```

<a id="sym-1872855"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1276 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()(RootT & root,size_t) const
```

AST · строки 1276–1414

```
1278 Операция — using ValueT = typename RootT::ValueType;
1279 Операция — using ChildT = typename RootT::ChildNodeType;
1280 Операция — using NonConstChildT = typename std::remove_const<ChildT>::type;
1282 Если (this->empty())
1282   Возвращает false
1285 Если (!mBackground)
1285   Записывает в mBackground значение &root.background()
1288 Объявляет — auto keyExistsInRoot = [](const auto& rootToTest, const Coord& key) -> bool { return rootToTest.getValueDepth(key) > -1; };
1293 Объявляет — constexpr uint8_t TILE = 0x1;
1294 Объявляет — constexpr uint8_t CHILD = 0x2;
1295 Объявляет — constexpr uint8_t TARGET_CHILD = 0x4;
1297 Объявляет — std::unordered_map<Coord, /*flags*/uint8_t> children;
1301 Если (root.getTableSize() > 0)
1302   Цикл — for (auto valueIter = root.cbeginValueAll(); valueIter; ++valueIter)
1303     Объявляет — const Coord& key = valueIter.getCoord();
1304     Вызывает children.insert({key, TILE})
1307   Цикл — for (auto childIter = root.cbeginChildOn(); childIter; ++childIter)
1308     Объявляет — const Coord& key = childIter.getCoord();
1309     Вызывает children.insert({key, CHILD | TARGET_CHILD})
1315 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
1316   Объявляет — const auto* mergeRoot = mergeTree.rootPtr();
1317   Если (!mergeRoot)
1317     Переходит к следующей итерации — continue;
1319   Цикл — for (auto valueIter = mergeRoot->cbeginValueAll(); valueIter; ++valueIter)
1320     Объявляет — const Coord& key = valueIter.getCoord();
1321     Объявляет — auto it = children.find(key);
1322     Если (it == children.end())
1324       Вызывает children.insert({key, TILE})
1325     Иначе
1327       Обновляет it->second операцией |= с TILE
1331   Цикл — for (auto childIter = mergeRoot->cbeginChildOn(); childIter; ++childIter)
1332     Объявляет — const Coord& key = childIter.getCoord();
1333     Объявляет — auto it = children.find(key);
1334     Если (it == children.end())
1336       Вызывает children.insert({key, CHILD})
1337     Иначе
1339       Обновляет it->second операцией |= с CHILD
1346 Перебор — for (const auto& it : children)
1347   Если (!keyExistsInRoot(root, it.first))
1348     Вызывает root.addTile(it.first, root.background(), false)
1354 Перебор — for (const auto& it : children)
1356   Объявляет — const Coord& key = it.first;
1360   Если (it.second & TARGET_CHILD)
1360     Переходит к следующей итерации — continue;
1362   Объявляет — ValueT value;
1363   Объявляет — const bool active = root.probeValue(key, value);
1365   Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
1366     Объявляет — const auto* mergeRoot = mergeTree.rootPtr();
1367     Если (!mergeRoot)
1367       Переходит к следующей итерации — continue;
1373     Объявляет — const auto* mergeNode = mergeRoot->template probeConstNode<ChildT>(key);
1374     Если (mergeNode)
1375       Объявляет — auto childPtr = mergeTree.template stealOrDeepCopyNode<ChildT>(key);
1376       Если (childPtr)
1378         Объявляет — merge_internal::ApplyTileSumToNodeOp<TreeT> applyOp(value, active);
1379         Вызывает applyOp.run(*childPtr)
1380         Вызывает root.addChild(childPtr.release())
1382       Выходит из ближайшего цикла или switch — break;
1385     Объявляет — ValueT mergeValue;
1386     Объявляет — const bool mergeActive = mergeRoot->probeValue(key, mergeValue);
1388     Если (active || mergeActive)
1389       Обновляет value операцией += с mergeValue
1390       Вызывает root.addTile(key, value, true)
1391     Иначе
1392       Обновляет value операцией += с mergeValue
1393       Вызывает root.addTile(key, value, false)
1397     Вызывает mergeTree.template addTile<NonConstChildT>(key, zeroVal<ValueT>(), false)
1403 Объявляет — ValueT background = root.background();
1405 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
1406   Объявляет — const auto* mergeRoot = mergeTree.rootPtr();
1407   Если (!mergeRoot)
1407     Переходит к следующей итерации — continue;
1408   Обновляет background операцией += с mergeRoot->background()
1411 Вызывает root.setBackground(background, /*updateChildNodes=*/false)
1413 Возвращает true
```

<a id="sym-1872856"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()::__anonaa0daeb80902

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1289 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()::__anonaa0daeb80902(const auto& rootToTest, const Coord& key)
```

Лямбда AST · строки 1289–1291

```
1288 Захват лямбды — []
1290 Возвращает rootToTest.getValueDepth(key) > -1
```

<a id="sym-1872857"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1418 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()(NodeT & node,size_t) const
```

AST · строки 1418–1471

```
1420 Операция — using ChildT = typename NodeT::ChildNodeType;
1421 Операция — using NonConstNodeT = typename std::remove_const<NodeT>::type;
1423 Если (this->empty())
1423   Возвращает false
1425 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
1426   Объявляет — const auto* mergeRoot = mergeTree.rootPtr();
1427   Если (!mergeRoot)
1427     Переходит к следующей итерации — continue;
1429   Объявляет — const auto* mergeNode = mergeTree.template probeConstNode<NonConstNodeT>(node.origin());
1430   Если (mergeNode)
1433     Цикл — for (auto iter = node.beginValueAll(); iter; ++iter)
1434       Если (mergeNode->isChildMaskOn(iter.pos()))
1436         Объявляет — auto childPtr = mergeTree.template stealOrDeepCopyNode<ChildT>(iter.getCoord());
1437         Если (childPtr)
1439           Объявляет — merge_internal::ApplyTileSumToNodeOp<TreeT> applyOp(*iter, iter.isValueOn());
1440           Вызывает applyOp.run(*childPtr)
1441           Вызывает node.addChild(childPtr.release())
1443       Иначе
1444         Объявляет — ValueT mergeValue;
1445         Объявляет — const bool mergeActive = mergeNode->probeValue(iter.getCoord(), mergeValue);
1446         Вызывает iter.setValue(*iter + mergeValue)
1447         Если (mergeActive && !iter.isValueOn())
1447           Вызывает iter.setValueOn()
1451   Иначе
1454     Если (mergeTree.hasMask())
1457       Объявляет — const ChildT* originalMergeNode = mergeRoot->template probeConstNode<ChildT>(node.origin());
1458       Если (originalMergeNode)
1458         Переходит к следующей итерации — continue;
1461     Объявляет — ValueT mergeValue;
1462     Объявляет — const bool mergeActive = mergeRoot->probeValue(node.origin(), mergeValue);
1463     Цикл — for (auto iter = node.beginValueAll(); iter; ++iter)
1464       Вызывает iter.setValue(*iter + mergeValue)
1465       Если (mergeActive && !iter.isValueOn())
1465         Вызывает iter.setValueOn()
1470 Возвращает true
```

<a id="sym-1872858"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1474 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 1474–1544

```
1476 Операция — using RootT = typename TreeT::RootNodeType;
1477 Операция — using RootChildT = typename RootT::ChildNodeType;
1478 Операция — using NonConstRootChildT = typename std::remove_const<RootChildT>::type;
1479 Операция — using LeafT = typename TreeT::LeafNodeType;
1480 Операция — using ValueT = typename LeafT::ValueType;
1481 Операция — using BufferT = typename LeafT::Buffer;
1482 Операция — using NonConstLeafT = typename std::remove_const<LeafT>::type;
1484 Если (this->empty())
1484   Возвращает false
1486 Объявляет — const Coord& ijk = leaf.origin();
1491 Вызывает merge_internal::UnallocatedBuffer<BufferT, ValueT>::allocateAndFill( leaf.buffer(), this->background())
1494 Объявляет — auto* data = leaf.buffer().data();
1496 Перебор — for (TreeToMerge<TreeT>& mergeTree : mTreesToMerge)
1497   Объявляет — const RootT* mergeRoot = mergeTree.rootPtr();
1498   Если (!mergeRoot)
1498     Переходит к следующей итерации — continue;
1500   Объявляет — const LeafT* mergeLeaf = mergeTree.template probeConstNode<NonConstLeafT>(ijk);
1501   Если (mergeLeaf)
1507     Если (merge_internal::UnallocatedBuffer<BufferT, ValueT>::isPartiallyConstructed( mergeLeaf->buffer()))
1509       Возвращает false
1512     Цикл — for (Index i = 0; i < LeafT::SIZE; ++i)
1513       Обновляет data[i] операцией += с mergeLeaf->getValue(i)
1516     Обновляет leaf.getValueMask() операцией |= с mergeLeaf->getValueMask()
1517   Иначе
1520     Если (mergeTree.hasMask())
1523       Объявляет — const LeafT* originalMergeLeaf = mergeRoot->template probeConstNode<NonConstLeafT>(ijk);
1524       Если (originalMergeLeaf)
1524         Переходит к следующей итерации — continue;
1527     Объявляет — const RootChildT* mergeRootChild = mergeRoot->template probeConstNode<NonConstRootChildT>(ijk);
1529     Объявляет — ValueT mergeValue;
1530     Объявляет — bool mergeActive = mergeRootChild ? mergeRootChild->probeValue(ijk, mergeValue) : mergeRoot->probeValue(ijk, mergeValue);
1533     Если (mergeValue != zeroVal<ValueT>())
1534       Цикл — for (Index i = 0; i < LeafT::SIZE; ++i)
1535         Обновляет data[i] операцией += с mergeValue
1539     Если (mergeActive)
1539       Вызывает leaf.setValuesOn()
1543 Возвращает false
```

<a id="sym-1872859"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::background

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Merge.h, строка 1548 · function

```
const typename SumMergeOp<TreeT>::ValueT & openvdb::OPENVDB_VERSION_NAME::tools::SumMergeOp::background() const
```

AST · строки 1548–1553

```
1551 Вызывает OPENVDB_ASSERT(mBackground)
1552 Возвращает *mBackground
```

<a id="sym-1872860"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 130 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume(const MeshDataAdapter & mesh,const math::Transform & transform,float exteriorBandWidth=3.0f,float interiorBandWidth=3.0f,int flags=0,typename GridType::template ValueConverter<Int32>::Type * polygonIndexGrid=nullptr,InteriorTest interiorTest=nullptr,InteriorTestStrategy interiorTestStrat=EVAL_EVERY_VOXEL)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873007)

<a id="sym-1872861"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 161 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume(Interrupter & interrupter,const MeshDataAdapter & mesh,const math::Transform & transform,float exteriorBandWidth=3.0f,float interiorBandWidth=3.0f,int flags=0,typename GridType::template ValueConverter<Int32>::Type * polygonIndexGrid=nullptr,InteriorTest interiorTest=nullptr,InteriorTestStrategy interiorTestStrategy=EVAL_EVERY_VOXEL)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873006)

<a id="sym-1872862"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::QuadAndTriangleDataAdapter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 189 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::QuadAndTriangleDataAdapter(const std::vector<PointType> & points,const std::vector<PolygonType> & polygons)
```

AST · строки 189–196

```
191 Инициализирует — : mPointArray(points.empty() ? nullptr : &points[0]) , mPointArraySize(points.size()) , mPolygonArray(polygons.empty() ? nullptr : &polygons[0]) , mPolygonArraySize(polygons.size())
195 Пустое тело функции.
```

<a id="sym-1872863"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::QuadAndTriangleDataAdapter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 198 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::QuadAndTriangleDataAdapter(const PointType * pointArray,size_t pointArraySize,const PolygonType * polygonArray,size_t polygonArraySize)
```

AST · строки 198–205

```
200 Инициализирует — : mPointArray(pointArray) , mPointArraySize(pointArraySize) , mPolygonArray(polygonArray) , mPolygonArraySize(polygonArraySize)
204 Пустое тело функции.
```

<a id="sym-1872864"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::polygonCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 207 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::polygonCount() const
```

AST · строки 207–207

```
207 Возвращает mPolygonArraySize
```

<a id="sym-1872865"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::pointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 208 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::pointCount() const
```

AST · строки 208–208

```
208 Возвращает mPointArraySize
```

<a id="sym-1872866"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::vertexCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 211 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::vertexCount(size_t n) const
```

AST · строки 211–213

```
212 Возвращает (PolygonType::size == 3 || mPolygonArray[n][3] == util::INVALID_IDX) ? 3 : 4
```

<a id="sym-1872867"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::getIndexSpacePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 217 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::QuadAndTriangleDataAdapter::getIndexSpacePoint(size_t n,size_t v,Vec3d & pos) const
```

AST · строки 217–222

```
218 Объявляет — const PointType& p = mPointArray[mPolygonArray[n][int(v)]];
219 Записывает в pos[0] значение double(p[0])
220 Записывает в pos[1] значение double(p[1])
221 Записывает в pos[2] значение double(p[2])
```

<a id="sym-1872868"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 258 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

[Разбор связанной реализации](symbols-1874.md#sym-1873010)

<a id="sym-1872869"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 267 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

[Разбор связанной реализации](symbols-1874.md#sym-1873011)

<a id="sym-1872870"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 292 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec4I> & quads,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

[Разбор связанной реализации](symbols-1874.md#sym-1873012)

<a id="sym-1872871"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 301 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec4I> & quads,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

[Разбор связанной реализации](symbols-1874.md#sym-1873013)

<a id="sym-1872872"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 327 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

[Разбор связанной реализации](symbols-1874.md#sym-1873014)

<a id="sym-1872873"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 337 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float halfWidth=float (LEVEL_SET_HALF_WIDTH))
```

[Разбор связанной реализации](symbols-1874.md#sym-1873015)

<a id="sym-1872874"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 366 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float exBandWidth,float inBandWidth)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873016)

<a id="sym-1872875"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 377 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float exBandWidth,float inBandWidth)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873017)

<a id="sym-1872876"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 403 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float bandWidth)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873018)

<a id="sym-1872877"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 413 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float bandWidth)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873019)

<a id="sym-1872878"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 433 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetBox(const math::BBox<VecType> & bbox,const openvdb::math::Transform & xform,typename VecType::ValueType halfWidth=LEVEL_SET_HALF_WIDTH)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873043)

<a id="sym-1872879"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::traceExteriorBoundaries

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 449 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::traceExteriorBoundaries(FloatTreeT & tree)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873001)

<a id="sym-1872880"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::EdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 464 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::EdgeData(float dist=1.0)
```

AST · строки 464–470

```
465 Инициализирует — : mXDist(dist), mYDist(dist), mZDist(dist) , mXPrim(util::INVALID_IDX) , mYPrim(util::INVALID_IDX) , mZPrim(util::INVALID_IDX)
469 Пустое тело функции.
```

<a id="sym-1872881"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 475 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator <(const EdgeData &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 475–475

```
475 Возвращает false
```

<a id="sym-1872882"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator >

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 476 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator >(const EdgeData &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 476–476

```
476 Возвращает false
```

<a id="sym-1872883"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 477 · function

```
EdgeData openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator +(const T &) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 477–477

```
477 Возвращает *this
```

<a id="sym-1872884"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 478 · function

```
EdgeData openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator -(const T &) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 478–478

```
478 Возвращает *this
```

<a id="sym-1872885"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 479 · function

```
EdgeData openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator -() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 479–479

```
479 Возвращает *this
```

<a id="sym-1872886"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 482 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::EdgeData::operator ==(const EdgeData & rhs) const
```

AST · строки 482–485

```
484 Возвращает mXPrim == rhs.mXPrim && mYPrim == rhs.mYPrim && mZPrim == rhs.mZPrim
```

<a id="sym-1872887"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::MeshToVoxelEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 498 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::MeshToVoxelEdgeData()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873040)

<a id="sym-1872888"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 508 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::convert(const std::vector<Vec3s> & pointList,const std::vector<Vec4I> & polygonList)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873041)

Комментарий исходника

```
@brief  Threaded method to extract voxel edge data, the closest
intersection point and corresponding primitive index,
from the given mesh.

@param pointList    List of points in grid index space, preferably unique
and shared by different polygons.
@param polygonList  List of triangles and/or quads.
```

<a id="sym-1872889"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::getEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 513 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::getEdgeData(Accessor & acc,const Coord & ijk,std::vector<Vec3d> & points,std::vector<Index32> & primitives)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873042)

Комментарий исходника

```
@brief  Returns intersection points with corresponding primitive
indices for the given @c ijk voxel.
```

<a id="sym-1872890"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 518 · function

```
Accessor openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::getAccessor()
```

Возвращает результат Accessor с аргументами mTree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–518

```
518 Возвращает Accessor(mTree)
```

<a id="sym-1872891"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 521 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::operator =(const MeshToVoxelEdgeData &)
```

AST · строки 521–521

```
521 Пустое тело функции.
```

<a id="sym-1872892"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformPoints::TransformPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 540 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformPoints::TransformPoints(const PointType * pointsIn,PointType * pointsOut,const math::Transform & xform)
```

AST · строки 540–544

```
542 Инициализирует — : mPointsIn(pointsIn), mPointsOut(pointsOut), mXform(&xform)
543 Пустое тело функции.
```

<a id="sym-1872893"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformPoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 546 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformPoints::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST с фрагментами · строки 546–564

```
548 Объявляет — Vec3d pos;
550 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
552   Объявляет — const PointType& wsP = mPointsIn[n];
553   Записывает в pos[0] значение double(wsP[0])
554   Записывает в pos[1] значение double(wsP[1])
555   Записывает в pos[2] значение double(wsP[2])
557   Записывает в pos значение mXform->worldToIndex(pos)
559   Объявляет — PointType& isP = mPointsOut[n];
560   Обновляет isP[0] операцией = typename с PointType::value_type(pos[0])
561   Обновляет isP[1] операцией = typename с PointType::value_type(pos[1])
562   Обновляет isP[2] операцией = typename с PointType::value_type(pos[2])
```

<a id="sym-1872894"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Tolerance::epsilon

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 575 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Tolerance::epsilon()
```

Возвращает результат ValueType с аргументами 1e-7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–575

```
575 Возвращает ValueType(1e-7)
```

<a id="sym-1872895"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Tolerance::minNarrowBandWidth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 576 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Tolerance::minNarrowBandWidth()
```

Возвращает результат ValueType с аргументами 1.0 + 1e-6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–576

```
576 Возвращает ValueType(1.0 + 1e-6)
```

<a id="sym-1872896"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::CombineLeafNodes::CombineLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 593 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::CombineLeafNodes::CombineLeafNodes(TreeType & lhsDistTree,Int32TreeType & lhsIdxTree,LeafNodeType ** rhsDistNodes,Int32LeafNodeType ** rhsIdxNodes)
```

AST · строки 593–600

```
595 Инициализирует — : mDistTree(&lhsDistTree) , mIdxTree(&lhsIdxTree) , mRhsDistNodes(rhsDistNodes) , mRhsIdxNodes(rhsIdxNodes)
599 Пустое тело функции.
```

<a id="sym-1872897"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::CombineLeafNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 602 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::CombineLeafNodes::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 602–644

```
604 Объявляет — tree::ValueAccessor<TreeType> distAcc(*mDistTree);
605 Объявляет — tree::ValueAccessor<Int32TreeType> idxAcc(*mIdxTree);
607 Операция — using DistValueType = typename LeafNodeType::ValueType;
608 Операция — using IndexValueType = typename Int32LeafNodeType::ValueType;
610 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
612   Объявляет — const Coord& origin = mRhsDistNodes[n]->origin();
614   Объявляет — LeafNodeType* lhsDistNode = distAcc.probeLeaf(origin);
615   Объявляет — Int32LeafNodeType* lhsIdxNode = idxAcc.probeLeaf(origin);
617   Объявляет — DistValueType* lhsDistData = lhsDistNode->buffer().data();
618   Объявляет — IndexValueType* lhsIdxData = lhsIdxNode->buffer().data();
620   Объявляет — const DistValueType* rhsDistData = mRhsDistNodes[n]->buffer().data();
621   Объявляет — const IndexValueType* rhsIdxData = mRhsIdxNodes[n]->buffer().data();
624   Цикл — for (Index32 offset = 0; offset < LeafNodeType::SIZE; ++offset)
626     Если (rhsIdxData[offset] != Int32(util::INVALID_IDX))
628       Объявляет — const DistValueType& lhsValue = lhsDistData[offset];
629       Объявляет — const DistValueType& rhsValue = rhsDistData[offset];
631       Если (rhsValue < lhsValue)
632         Вызывает lhsDistNode->setValueOn(offset, rhsValue)
633         Вызывает lhsIdxNode->setValueOn(offset, rhsIdxData[offset])
634       Иначе
634         Если (math::isExactlyEqual(rhsValue, lhsValue))
635           Вызывает lhsIdxNode->setValueOn(offset, std::min(lhsIdxData[offset], rhsIdxData[offset]))
641   Операция — delete mRhsDistNodes[n]
642   Операция — delete mRhsIdxNodes[n]
```

<a id="sym-1872898"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StashOriginAndStoreOffset::StashOriginAndStoreOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 664 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StashOriginAndStoreOffset::StashOriginAndStoreOffset(std::vector<LeafNodeType * > & nodes,Coord * coordinates)
```

AST · строки 664–667

```
665 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]), mCoordinates(coordinates)
666 Пустое тело функции.
```

<a id="sym-1872899"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StashOriginAndStoreOffset::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 669 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StashOriginAndStoreOffset::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 669–675

```
670 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
671   Объявляет — Coord& origin = const_cast<Coord&>(mNodes[n]->origin());
672   Записывает в mCoordinates[n] значение origin
673   Записывает в origin[0] значение static_cast<int>(n)
```

<a id="sym-1872900"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RestoreOrigin::RestoreOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 687 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RestoreOrigin::RestoreOrigin(std::vector<LeafNodeType * > & nodes,const Coord * coordinates)
```

AST · строки 687–690

```
688 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]), mCoordinates(coordinates)
689 Пустое тело функции.
```

<a id="sym-1872901"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RestoreOrigin::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 692 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RestoreOrigin::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 692–697

```
693 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
694   Объявляет — Coord& origin = const_cast<Coord&>(mNodes[n]->origin());
695   Записывает в origin[0] значение mCoordinates[n][0]
```

<a id="sym-1872902"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::ComputeNodeConnectivity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 710 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::ComputeNodeConnectivity(const TreeType & tree,const Coord * coordinates,size_t * offsets,size_t numNodes,const CoordBBox & bbox)
```

AST · строки 710–718

```
712 Инициализирует — : mTree(&tree) , mCoordinates(coordinates) , mOffsets(offsets) , mNumNodes(numNodes) , mBBox(bbox)
717 Пустое тело функции.
```

<a id="sym-1872903"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::ComputeNodeConnectivity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 720 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::ComputeNodeConnectivity(const ComputeNodeConnectivity &)
```

Явное объявление · строки 720–720

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1872904"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 723 · prototype

```
ComputeNodeConnectivity & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::operator =(const ComputeNodeConnectivity &)
```

Явное объявление · строки 723–723

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1872905"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 725 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 725–747

```
727 Объявляет — size_t* offsetsNextX = mOffsets;
728 Объявляет — size_t* offsetsPrevX = mOffsets + mNumNodes;
729 Объявляет — size_t* offsetsNextY = mOffsets + mNumNodes * 2;
730 Объявляет — size_t* offsetsPrevY = mOffsets + mNumNodes * 3;
731 Объявляет — size_t* offsetsNextZ = mOffsets + mNumNodes * 4;
732 Объявляет — size_t* offsetsPrevZ = mOffsets + mNumNodes * 5;
734 Объявляет — tree::ValueAccessor<const TreeType> acc(*mTree);
735 Объявляет — Coord ijk;
736 Объявляет — const Int32 DIM = static_cast<Int32>(LeafNodeType::DIM);
738 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
739   Объявляет — const Coord& origin = mCoordinates[n];
740   Записывает в offsetsNextX[n] значение findNeighbourNode(acc, origin, Coord(DIM, 0, 0))
741   Записывает в offsetsPrevX[n] значение findNeighbourNode(acc, origin, Coord(-DIM, 0, 0))
742   Записывает в offsetsNextY[n] значение findNeighbourNode(acc, origin, Coord(0, DIM, 0))
743   Записывает в offsetsPrevY[n] значение findNeighbourNode(acc, origin, Coord(0, -DIM, 0))
744   Записывает в offsetsNextZ[n] значение findNeighbourNode(acc, origin, Coord(0, 0, DIM))
745   Записывает в offsetsPrevZ[n] значение findNeighbourNode(acc, origin, Coord(0, 0, -DIM))
```

<a id="sym-1872906"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::findNeighbourNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 749 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeNodeConnectivity::findNeighbourNode(tree::ValueAccessor<const TreeType> & acc,const Coord & start,const Coord & step) const
```

AST · строки 749–762

```
752 Объявляет — Coord ijk = start + step;
753 Объявляет — CoordBBox bbox(mBBox);
755 Цикл с условием — while (bbox.isInside(ijk))
756   Объявляет — const LeafNodeType* node = acc.probeConstLeaf(ijk);
757   Если (node)
757     Возвращает static_cast<size_t>(node->origin()[0])
758   Обновляет ijk операцией += с step
761 Возвращает std::numeric_limits<size_t>::max()
```

<a id="sym-1872907"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::LeafNodeConnectivityTable

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 782 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::LeafNodeConnectivityTable(TreeType & tree)
```

AST · строки 782–809

```
784 Вызывает mLeafNodes.reserve(tree.leafCount())
785 Вызывает tree.getNodes(mLeafNodes)
787 Если (mLeafNodes.empty())
787   Завершает вызов без значения
789 Объявляет — CoordBBox bbox;
790 Вызывает tree.evalLeafBoundingBox(bbox)
792 Объявляет — const tbb::blocked_range<size_t> range(0, mLeafNodes.size());
796 Объявляет — std::unique_ptr<Coord[]> coordinates{new Coord[mLeafNodes.size()]};
797 Вызывает tbb::parallel_for(range, StashOriginAndStoreOffset<TreeType>(mLeafNodes, coordinates.get()))
801 Вызывает mOffsets.reset(new size_t[mLeafNodes.size() * 6])
804 Вызывает tbb::parallel_for(range, ComputeNodeConnectivity<TreeType>( tree, coordinates.get(), mOffsets.get(), mLeafNodes.size(), bbox))
808 Вызывает tbb::parallel_for(range, RestoreOrigin<TreeType>(mLeafNodes, coordinates.get()))
```

<a id="sym-1872908"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 811 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::size() const
```

Возвращает результат mLeafNodes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–811

```
811 Возвращает mLeafNodes.size()
```

<a id="sym-1872909"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::nodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 813 · function

```
std::vector<LeafNodeType * > & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::nodes()
```

Границы Ctags · строки 813–813

```
813 Возвращает mLeafNodes
```

<a id="sym-1872910"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::nodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 814 · function

```
const std::vector<LeafNodeType * > & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::nodes() const
```

Границы Ctags · строки 814–814

```
814 Возвращает mLeafNodes
```

<a id="sym-1872911"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsNextX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 817 · function

```
const size_t * openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsNextX() const
```

Возвращает результат mOffsets.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–817

```
817 Возвращает mOffsets.get()
```

<a id="sym-1872912"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsPrevX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 818 · function

```
const size_t * openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsPrevX() const
```

AST · строки 818–818

```
818 Возвращает mOffsets.get() + mLeafNodes.size()
```

<a id="sym-1872913"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsNextY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 820 · function

```
const size_t * openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsNextY() const
```

AST · строки 820–820

```
820 Возвращает mOffsets.get() + mLeafNodes.size() * 2
```

<a id="sym-1872914"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsPrevY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 821 · function

```
const size_t * openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsPrevY() const
```

AST · строки 821–821

```
821 Возвращает mOffsets.get() + mLeafNodes.size() * 3
```

<a id="sym-1872915"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsNextZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 823 · function

```
const size_t * openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsNextZ() const
```

AST · строки 823–823

```
823 Возвращает mOffsets.get() + mLeafNodes.size() * 4
```

<a id="sym-1872916"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsPrevZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 824 · function

```
const size_t * openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::LeafNodeConnectivityTable::offsetsPrevZ() const
```

AST · строки 824–824

```
824 Возвращает mOffsets.get() + mLeafNodes.size() * 5
```

<a id="sym-1872917"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SweepExteriorSign::SweepExteriorSign

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 843 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SweepExteriorSign::SweepExteriorSign(Axis axis,const std::vector<size_t> & startNodeIndices,ConnectivityTable & connectivity)
```

AST · строки 843–849

```
845 Инициализирует — : mStartNodeIndices(startNodeIndices.empty() ? nullptr : &startNodeIndices[0]) , mConnectivity(&connectivity) , mAxis(axis)
848 Пустое тело функции.
```

<a id="sym-1872918"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SweepExteriorSign::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 851 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SweepExteriorSign::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 851–926

```
853 Объявляет — constexpr Int32 DIM = static_cast<Int32>(LeafNodeType::DIM);
855 Объявляет — std::vector<LeafNodeType*>& nodes = mConnectivity->nodes();
858 Объявляет — size_t idxA = 0, idxB = 1;
859 Объявляет — Int32 step = 1;
861 Объявляет — const size_t* nextOffsets = mConnectivity->offsetsNextZ();
862 Объявляет — const size_t* prevOffsets = mConnectivity->offsetsPrevZ();
864 Если (mAxis == Y_AXIS)
866   Записывает в idxA значение 0
867   Записывает в idxB значение 2
868   Записывает в step значение DIM
870   Записывает в nextOffsets значение mConnectivity->offsetsNextY()
871   Записывает в prevOffsets значение mConnectivity->offsetsPrevY()
873 Иначе
873   Если (mAxis == X_AXIS)
875     Записывает в idxA значение 1
876     Записывает в idxB значение 2
877     Записывает в step значение DIM*DIM
879     Записывает в nextOffsets значение mConnectivity->offsetsNextX()
880     Записывает в prevOffsets значение mConnectivity->offsetsPrevX()
883 Объявляет — Coord ijk(0, 0, 0);
885 Объявляет — Int32& a = ijk[idxA];
886 Объявляет — Int32& b = ijk[idxB];
888 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
890   Объявляет — size_t startOffset = mStartNodeIndices[n];
891   Объявляет — size_t lastOffset = startOffset;
893   Объявляет — Int32 pos(0);
895   Цикл — for (a = 0; a < DIM; ++a)
896     Цикл — for (b = 0; b < DIM; ++b)
898       Записывает в pos значение static_cast<Int32>(LeafNodeType::coordToOffset(ijk))
899       Объявляет — size_t offset = startOffset;
902       Цикл с условием — while ( offset != ConnectivityTable::INVALID_OFFSET && traceVoxelLine(*nodes[offset], pos, step) )
905         Записывает в lastOffset значение offset
906         Записывает в offset значение nextOffsets[offset]
910       Записывает в offset значение lastOffset
911       Цикл с условием — while (offset != ConnectivityTable::INVALID_OFFSET)
912         Записывает в lastOffset значение offset
913         Записывает в offset значение nextOffsets[offset]
917       Записывает в offset значение lastOffset
918       Обновляет pos операцией += с step * (DIM - 1)
919       Цикл с условием — while ( offset != ConnectivityTable::INVALID_OFFSET && traceVoxelLine(*nodes[offset], pos, -step))
921         Записывает в offset значение prevOffsets[offset]
```

<a id="sym-1872919"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SweepExteriorSign::traceVoxelLine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 929 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SweepExteriorSign::traceVoxelLine(LeafNodeType & node,Int32 pos,const Int32 step) const
```

AST · строки 929–953

```
931 Объявляет — ValueType* data = node.buffer().data();
933 Объявляет — bool isOutside = true;
935 Цикл — for (Index i = 0; i < LeafNodeType::DIM; ++i)
937   Вызывает OPENVDB_ASSERT(pos >= 0)
938   Объявляет — ValueType& dist = data[pos];
940   Если (dist < ValueType(0.0))
941     Записывает в isOutside значение true
942   Иначе
944     Если (!(dist > ValueType(0.75)))
944       Записывает в isOutside значение false
946     Если (isOutside)
946       Записывает в dist значение ValueType(-dist)
949   Обновляет pos операцией += с step
952 Возвращает isOutside
```

<a id="sym-1872920"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::seedFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 966 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::seedFill(LeafNodeType & node)
```

AST · строки 966–1037

```
968 Операция — using ValueType = typename LeafNodeType::ValueType;
969 Операция — using Queue = std::deque<Index>;
972 Объявляет — ValueType* data = node.buffer().data();
975 Объявляет — Queue seedPoints;
976 Цикл — for (Index pos = 0; pos < LeafNodeType::SIZE; ++pos)
977   Если (data[pos] < 0.0)
977     Вызывает seedPoints.push_back(pos)
980 Если (seedPoints.empty())
980   Завершает вызов без значения
983 Цикл — for (Queue::iterator it = seedPoints.begin(); it != seedPoints.end(); ++it)
984   Объявляет — ValueType& dist = data[*it];
985   Записывает в dist значение -dist
990 Объявляет — Coord ijk(0, 0, 0);
991 Объявляет — Index pos(0), nextPos(0);
993 Цикл с условием — while (!seedPoints.empty())
995   Записывает в pos значение seedPoints.back()
996   Вызывает seedPoints.pop_back()
998   Объявляет — ValueType& dist = data[pos];
1000   Если (!(dist < ValueType(0.0)))
1002     Записывает в dist значение -dist
1004     Записывает в ijk значение LeafNodeType::offsetToLocalCoord(pos)
1006     Если (ijk[0] != 0)
1007       Записывает в nextPos значение pos - LeafNodeType::DIM * LeafNodeType::DIM
1008       Если (data[nextPos] > ValueType(0.75))
1008         Вызывает seedPoints.push_back(nextPos)
1011     Если (ijk[0] != (LeafNodeType::DIM - 1))
1012       Записывает в nextPos значение pos + LeafNodeType::DIM * LeafNodeType::DIM
1013       Если (data[nextPos] > ValueType(0.75))
1013         Вызывает seedPoints.push_back(nextPos)
1016     Если (ijk[1] != 0)
1017       Записывает в nextPos значение pos - LeafNodeType::DIM
1018       Если (data[nextPos] > ValueType(0.75))
1018         Вызывает seedPoints.push_back(nextPos)
1021     Если (ijk[1] != (LeafNodeType::DIM - 1))
1022       Записывает в nextPos значение pos + LeafNodeType::DIM
1023       Если (data[nextPos] > ValueType(0.75))
1023         Вызывает seedPoints.push_back(nextPos)
1026     Если (ijk[2] != 0)
1027       Записывает в nextPos значение pos - 1
1028       Если (data[nextPos] > ValueType(0.75))
1028         Вызывает seedPoints.push_back(nextPos)
1031     Если (ijk[2] != (LeafNodeType::DIM - 1))
1032       Записывает в nextPos значение pos + 1
1033       Если (data[nextPos] > ValueType(0.75))
1033         Вызывает seedPoints.push_back(nextPos)
```

<a id="sym-1872921"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::scanFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1042 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::scanFill(LeafNodeType & node)
```

AST · строки 1042–1107

```
1044 Объявляет — bool updatedNode = false;
1046 Операция — using ValueType = typename LeafNodeType::ValueType;
1047 Объявляет — ValueType* data = node.buffer().data();
1049 Объявляет — Coord ijk(0, 0, 0);
1051 Объявляет — bool updatedSign = true;
1052 Цикл с условием — while (updatedSign)
1054   Записывает в updatedSign значение false
1056   Цикл — for (Index pos = 0; pos < LeafNodeType::SIZE; ++pos)
1058     Объявляет — ValueType& dist = data[pos];
1060     Если (!(dist < ValueType(0.0)) && dist > ValueType(0.75))
1062       Записывает в ijk значение LeafNodeType::offsetToLocalCoord(pos)
1065       Если (ijk[2] != 0 && data[pos - 1] < ValueType(0.0))
1066         Записывает в updatedSign значение true
1067         Записывает в dist значение ValueType(-dist)
1070       Иначе
1070         Если (ijk[2] != (LeafNodeType::DIM - 1) && data[pos + 1] < ValueType(0.0))
1071           Записывает в updatedSign значение true
1072           Записывает в dist значение ValueType(-dist)
1075         Иначе
1075           Если (ijk[1] != 0 && data[pos - LeafNodeType::DIM] < ValueType(0.0))
1076             Записывает в updatedSign значение true
1077             Записывает в dist значение ValueType(-dist)
1080           Иначе
1080             Если (ijk[1] != (LeafNodeType::DIM - 1) && data[pos + LeafNodeType::DIM] < ValueType(0.0))
1083               Записывает в updatedSign значение true
1084               Записывает в dist значение ValueType(-dist)
1087             Иначе
1087               Если (ijk[0] != 0 && data[pos - LeafNodeType::DIM * LeafNodeType::DIM] < ValueType(0.0))
1090                 Записывает в updatedSign значение true
1091                 Записывает в dist значение ValueType(-dist)
1094               Иначе
1094                 Если (ijk[0] != (LeafNodeType::DIM - 1) && data[pos + LeafNodeType::DIM * LeafNodeType::DIM] < ValueType(0.0))
1097                   Записывает в updatedSign значение true
1098                   Записывает в dist значение ValueType(-dist)
1103   Обновляет updatedNode операцией |= с updatedSign
1106 Возвращает updatedNode
```

<a id="sym-1872922"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedFillExteriorSign::SeedFillExteriorSign

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1117 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedFillExteriorSign::SeedFillExteriorSign(std::vector<LeafNodeType * > & nodes,const bool * changedNodeMask)
```

AST · строки 1117–1121

```
1118 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]) , mChangedNodeMask(changedNodeMask)
1120 Пустое тело функции.
```

<a id="sym-1872923"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedFillExteriorSign::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1123 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedFillExteriorSign::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1123–1134

```
1124 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1125   Если (mChangedNodeMask[n])
1131     Вызывает scanFill(*mNodes[n])
```

<a id="sym-1872924"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::FillArray::FillArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1144 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::FillArray::FillArray(ValueType * array,const ValueType v)
```

AST · строки 1144–1144

```
1144 Инициализирует — : mArray(array), mValue(v)
1144 Пустое тело функции.
```

<a id="sym-1872925"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::FillArray::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1146 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::FillArray::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1146–1151

```
1147 Объявляет — const ValueType v = mValue;
1148 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1149   Записывает в mArray[n] значение v
```

<a id="sym-1872926"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::fillArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1160 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::fillArray(ValueType * array,const ValueType val,const size_t length)
```

AST · строки 1160–1166

```
1162 Объявляет — const auto grainSize = std::max<size_t>( length / tbb::this_task_arena::max_concurrency(), 1024);
1164 Объявляет — const tbb::blocked_range<size_t> range(0, length, grainSize);
1165 Вызывает tbb::parallel_for(range, FillArray<ValueType>(array, val), tbb::simple_partitioner())
```

<a id="sym-1872927"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SyncVoxelMask::SyncVoxelMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1176 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SyncVoxelMask::SyncVoxelMask(std::vector<LeafNodeType * > & nodes,const bool * changedNodeMask,bool * changedVoxelMask)
```

AST · строки 1176–1182

```
1178 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]) , mChangedNodeMask(changedNodeMask) , mChangedVoxelMask(changedVoxelMask)
1181 Пустое тело функции.
```

<a id="sym-1872928"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SyncVoxelMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1184 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SyncVoxelMask::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1184–1200

```
1185 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1187   Если (mChangedNodeMask[n])
1188     Объявляет — bool* mask = &mChangedVoxelMask[n * LeafNodeType::SIZE];
1190     Объявляет — ValueType* data = mNodes[n]->buffer().data();
1192     Цикл — for (Index pos = 0; pos < LeafNodeType::SIZE; ++pos)
1193       Если (mask[pos])
1194         Записывает в data[pos] значение ValueType(-data[pos])
1195         Записывает в mask[pos] значение false
```

<a id="sym-1872929"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::SeedPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1216 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::SeedPoints(ConnectivityTable & connectivity,bool * changedNodeMask,bool * nodeMask,bool * changedVoxelMask)
```

AST · строки 1216–1223

```
1218 Инициализирует — : mConnectivity(&connectivity) , mChangedNodeMask(changedNodeMask) , mNodeMask(nodeMask) , mChangedVoxelMask(changedVoxelMask)
1222 Пустое тело функции.
```

<a id="sym-1872930"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1225 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1225–1241

```
1227 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1228   Объявляет — bool changedValue = false;
1230   Обновляет changedValue операцией |= с processZ(n, /*firstFace=*/true)
1231   Обновляет changedValue операцией |= с processZ(n, /*firstFace=*/false)
1233   Обновляет changedValue операцией |= с processY(n, /*firstFace=*/true)
1234   Обновляет changedValue операцией |= с processY(n, /*firstFace=*/false)
1236   Обновляет changedValue операцией |= с processX(n, /*firstFace=*/true)
1237   Обновляет changedValue операцией |= с processX(n, /*firstFace=*/false)
1239   Записывает в mNodeMask[n] значение changedValue
```

<a id="sym-1872931"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::processZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1244 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::processZ(const size_t n,bool firstFace) const
```

AST · строки 1244–1280

```
1246 Объявляет — const size_t offset = firstFace ? mConnectivity->offsetsPrevZ()[n] : mConnectivity->offsetsNextZ()[n];
1248 Если (offset != ConnectivityTable::INVALID_OFFSET && mChangedNodeMask[offset])
1250   Объявляет — bool* mask = &mChangedVoxelMask[n * LeafNodeType::SIZE];
1252   Объявляет — const ValueType* lhsData = mConnectivity->nodes()[n]->buffer().data();
1253   Объявляет — const ValueType* rhsData = mConnectivity->nodes()[offset]->buffer().data();
1255   Объявляет — const Index lastOffset = LeafNodeType::DIM - 1;
1256   Объявляет — const Index lhsOffset = firstFace ? 0 : lastOffset, rhsOffset = firstFace ? lastOffset : 0;
1259   Объявляет — Index tmpPos(0), pos(0);
1260   Объявляет — bool changedValue = false;
1262   Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
1263     Записывает в tmpPos значение x << (2 * LeafNodeType::LOG2DIM)
1264     Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
1265       Записывает в pos значение tmpPos + (y << LeafNodeType::LOG2DIM)
1267       Если (lhsData[pos + lhsOffset] > ValueType(0.75))
1268         Если (rhsData[pos + rhsOffset] < ValueType(0.0))
1269           Записывает в changedValue значение true
1270           Записывает в mask[pos + lhsOffset] значение true
1276   Возвращает changedValue
1279 Возвращает false
```

<a id="sym-1872932"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::processY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1282 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::processY(const size_t n,bool firstFace) const
```

AST · строки 1282–1318

```
1284 Объявляет — const size_t offset = firstFace ? mConnectivity->offsetsPrevY()[n] : mConnectivity->offsetsNextY()[n];
1286 Если (offset != ConnectivityTable::INVALID_OFFSET && mChangedNodeMask[offset])
1288   Объявляет — bool* mask = &mChangedVoxelMask[n * LeafNodeType::SIZE];
1290   Объявляет — const ValueType* lhsData = mConnectivity->nodes()[n]->buffer().data();
1291   Объявляет — const ValueType* rhsData = mConnectivity->nodes()[offset]->buffer().data();
1293   Объявляет — const Index lastOffset = LeafNodeType::DIM * (LeafNodeType::DIM - 1);
1294   Объявляет — const Index lhsOffset = firstFace ? 0 : lastOffset, rhsOffset = firstFace ? lastOffset : 0;
1297   Объявляет — Index tmpPos(0), pos(0);
1298   Объявляет — bool changedValue = false;
1300   Цикл — for (Index x = 0; x < LeafNodeType::DIM; ++x)
1301     Записывает в tmpPos значение x << (2 * LeafNodeType::LOG2DIM)
1302     Цикл — for (Index z = 0; z < LeafNodeType::DIM; ++z)
1303       Записывает в pos значение tmpPos + z
1305       Если (lhsData[pos + lhsOffset] > ValueType(0.75))
1306         Если (rhsData[pos + rhsOffset] < ValueType(0.0))
1307           Записывает в changedValue значение true
1308           Записывает в mask[pos + lhsOffset] значение true
1314   Возвращает changedValue
1317 Возвращает false
```

<a id="sym-1872933"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::processX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1320 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::SeedPoints::processX(const size_t n,bool firstFace) const
```

AST · строки 1320–1356

```
1322 Объявляет — const size_t offset = firstFace ? mConnectivity->offsetsPrevX()[n] : mConnectivity->offsetsNextX()[n];
1324 Если (offset != ConnectivityTable::INVALID_OFFSET && mChangedNodeMask[offset])
1326   Объявляет — bool* mask = &mChangedVoxelMask[n * LeafNodeType::SIZE];
1328   Объявляет — const ValueType* lhsData = mConnectivity->nodes()[n]->buffer().data();
1329   Объявляет — const ValueType* rhsData = mConnectivity->nodes()[offset]->buffer().data();
1331   Объявляет — const Index lastOffset = LeafNodeType::DIM * LeafNodeType::DIM * (LeafNodeType::DIM-1);
1332   Объявляет — const Index lhsOffset = firstFace ? 0 : lastOffset, rhsOffset = firstFace ? lastOffset : 0;
1335   Объявляет — Index tmpPos(0), pos(0);
1336   Объявляет — bool changedValue = false;
1338   Цикл — for (Index y = 0; y < LeafNodeType::DIM; ++y)
1339     Записывает в tmpPos значение y << LeafNodeType::LOG2DIM
1340     Цикл — for (Index z = 0; z < LeafNodeType::DIM; ++z)
1341       Записывает в pos значение tmpPos + z
1343       Если (lhsData[pos + lhsOffset] > ValueType(0.75))
1344         Если (rhsData[pos + rhsOffset] < ValueType(0.0))
1345           Записывает в changedValue значение true
1346           Записывает в mask[pos + lhsOffset] значение true
1352   Возвращает changedValue
1355 Возвращает false
```

<a id="sym-1872934"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeIntersectingVoxelSign::ComputeIntersectingVoxelSign

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1380 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeIntersectingVoxelSign::ComputeIntersectingVoxelSign(std::vector<LeafNodeType * > & distNodes,const TreeType & distTree,const Int32TreeType & indexTree,const MeshDataAdapter & mesh)
```

AST · строки 1380–1391

```
1385 Инициализирует — : mDistNodes(distNodes.empty() ? nullptr : &distNodes[0]) , mDistTree(&distTree) , mIndexTree(&indexTree) , mMesh(&mesh) , mLocalDataTable(new LocalDataTable())
1390 Пустое тело функции.
```

<a id="sym-1872935"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeIntersectingVoxelSign::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1394 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeIntersectingVoxelSign::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1394–1519

```
1396 Объявляет — tree::ValueAccessor<const TreeType> distAcc(*mDistTree);
1397 Объявляет — tree::ValueAccessor<const Int32TreeType> idxAcc(*mIndexTree);
1399 Объявляет — ValueType nval;
1400 Объявляет — CoordBBox bbox;
1401 Объявляет — Index xPos(0), yPos(0);
1402 Объявляет — Coord ijk, nijk, nodeMin, nodeMax;
1403 Объявляет — Vec3d cp, xyz, nxyz, dir1, dir2;
1405 Объявляет — LocalData& localData = mLocalDataTable->local();
1407 Объявляет — PointArray& points = localData.first;
1408 Если (!points)
1408   Вызывает points.reset(new Vec3d[LeafNodeType::SIZE * 2])
1410 Объявляет — MaskArray& mask = localData.second;
1411 Если (!mask)
1411   Вызывает mask.reset(new bool[LeafNodeType::SIZE])
1414 Объявляет — typename LeafNodeType::ValueOnCIter it;
1416 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1418   Объявляет — LeafNodeType& node = *mDistNodes[n];
1419   Объявляет — ValueType* data = node.buffer().data();
1421   Объявляет — const Int32LeafNodeType* idxNode = idxAcc.probeConstLeaf(node.origin());
1422   Объявляет — const Int32* idxData = idxNode->buffer().data();
1424   Записывает в nodeMin значение node.origin()
1425   Записывает в nodeMax значение nodeMin.offsetBy(LeafNodeType::DIM - 1)
1428   Вызывает memset(mask.get(), 0, sizeof(bool) * LeafNodeType::SIZE)
1430   Цикл — for (it = node.cbeginValueOn(); it; ++it)
1431     Объявляет — Index pos = it.pos();
1433     Объявляет — ValueType& dist = data[pos];
1434     Если (dist < 0.0 || dist > 0.75)
1434       Переходит к следующей итерации — continue;
1436     Записывает в ijk значение node.offsetToGlobalCoord(pos)
1438     Записывает в xyz[0] значение double(ijk[0])
1439     Записывает в xyz[1] значение double(ijk[1])
1440     Записывает в xyz[2] значение double(ijk[2])
1443     Записывает в bbox.min() значение Coord::maxComponent(ijk.offsetBy(-1), nodeMin)
1444     Записывает в bbox.max() значение Coord::minComponent(ijk.offsetBy(1), nodeMax)
1446     Объявляет — bool flipSign = false;
1448     Цикл — for (nijk[0] = bbox.min()[0]; nijk[0] <= bbox.max()[0] && !flipSign; ++nijk[0])
1449       Записывает в xPos значение (nijk[0] & (LeafNodeType::DIM - 1u)) << (2 * LeafNodeType::LOG2DIM)
1450       Цикл — for (nijk[1]=bbox.min()[1]; nijk[1] <= bbox.max()[1] && !flipSign; ++nijk[1])
1451         Записывает в yPos значение xPos + ((nijk[1] & (LeafNodeType::DIM-1u)) << LeafNodeType::LOG2DIM)
1452         Цикл — for (nijk[2] = bbox.min()[2]; nijk[2] <= bbox.max()[2]; ++nijk[2])
1453           Записывает в pos значение yPos + (nijk[2] & (LeafNodeType::DIM - 1u))
1455           Объявляет — const Int32& polyIdx = idxData[pos];
1457           Если (polyIdx == Int32(util::INVALID_IDX) || !(data[pos] < -0.75))
1458             Переходит к следующей итерации — continue;
1460           Объявляет — const Index pointIndex = pos * 2;
1462           Если (!mask[pos])
1464             Записывает в mask[pos] значение true
1466             Записывает в nxyz[0] значение double(nijk[0])
1467             Записывает в nxyz[1] значение double(nijk[1])
1468             Записывает в nxyz[2] значение double(nijk[2])
1470             Объявляет — Vec3d& point = points[pointIndex];
1472             Записывает в point значение closestPoint(nxyz, polyIdx)
1474             Объявляет — Vec3d& direction = points[pointIndex + 1];
1475             Записывает в direction значение nxyz - point
1476             Вызывает direction.normalize()
1479           Записывает в dir1 значение xyz - points[pointIndex]
1480           Вызывает dir1.normalize()
1482           Если (points[pointIndex + 1].dot(dir1) > 0.0)
1483             Записывает в flipSign значение true
1484             Выходит из ближайшего цикла или switch — break;
1490     Если (flipSign)
1491       Записывает в dist значение -dist
1492     Иначе
1493       Цикл — for (Int32 m = 0; m < 26; ++m)
1494         Записывает в nijk значение ijk + util::COORD_OFFSETS[m]
1496         Если (!bbox.isInside(nijk) && distAcc.probeValue(nijk, nval) && nval<-0.75)
1497           Записывает в nxyz[0] значение double(nijk[0])
1498           Записывает в nxyz[1] значение double(nijk[1])
1499           Записывает в nxyz[2] значение double(nijk[2])
1501           Записывает в cp значение closestPoint(nxyz, idxAcc.getValue(nijk))
1503           Записывает в dir1 значение xyz - cp
1504           Вызывает dir1.normalize()
1506           Записывает в dir2 значение nxyz - cp
1507           Вызывает dir2.normalize()
1509           Если (dir2.dot(dir1) > 0.0)
1510             Записывает в dist значение -dist
1511             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1872936"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeIntersectingVoxelSign::closestPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1523 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ComputeIntersectingVoxelSign::closestPoint(const Vec3d & center,Int32 polyIdx) const
```

AST · строки 1523–1546

```
1525 Объявляет — Vec3d a, b, c, cp, uvw;
1527 Объявляет — const size_t polygon = size_t(polyIdx);
1528 Вызывает mMesh->getIndexSpacePoint(polygon, 0, a)
1529 Вызывает mMesh->getIndexSpacePoint(polygon, 1, b)
1530 Вызывает mMesh->getIndexSpacePoint(polygon, 2, c)
1532 Записывает в cp значение closestPointOnTriangleToPoint(a, c, b, center, uvw)
1534 Если (4 == mMesh->vertexCount(polygon))
1536   Вызывает mMesh->getIndexSpacePoint(polygon, 3, b)
1538   Записывает в c значение closestPointOnTriangleToPoint(a, b, c, center, uvw)
1540   Если ((center - c).lengthSqr() < (center - cp).lengthSqr())
1541     Записывает в cp значение c
1545 Возвращает cp
```

<a id="sym-1872937"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::maskNodeInternalNeighbours

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1563 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::maskNodeInternalNeighbours(const Index pos,bool (& mask)[26])
```

AST · строки 1563–1626

```
1565 Операция — using NodeT = LeafNodeType;
1567 Объявляет — const Coord ijk = NodeT::offsetToLocalCoord(pos);
1571 Записывает в mask[0] значение ijk[0] != (NodeT::DIM - 1)
1573 Записывает в mask[1] значение ijk[0] != 0
1575 Записывает в mask[2] значение ijk[1] != (NodeT::DIM - 1)
1577 Записывает в mask[3] значение ijk[1] != 0
1579 Записывает в mask[4] значение ijk[2] != (NodeT::DIM - 1)
1581 Записывает в mask[5] значение ijk[2] != 0
1585 Записывает в mask[6] значение mask[0] && mask[5]
1587 Записывает в mask[7] значение mask[1] && mask[5]
1589 Записывает в mask[8] значение mask[0] && mask[4]
1591 Записывает в mask[9] значение mask[1] && mask[4]
1593 Записывает в mask[10] значение mask[0] && mask[2]
1595 Записывает в mask[11] значение mask[1] && mask[2]
1597 Записывает в mask[12] значение mask[0] && mask[3]
1599 Записывает в mask[13] значение mask[1] && mask[3]
1601 Записывает в mask[14] значение mask[3] && mask[4]
1603 Записывает в mask[15] значение mask[3] && mask[5]
1605 Записывает в mask[16] значение mask[2] && mask[4]
1607 Записывает в mask[17] значение mask[2] && mask[5]
1611 Записывает в mask[18] значение mask[1] && mask[3] && mask[5]
1613 Записывает в mask[19] значение mask[1] && mask[3] && mask[4]
1615 Записывает в mask[20] значение mask[0] && mask[3] && mask[4]
1617 Записывает в mask[21] значение mask[0] && mask[3] && mask[5]
1619 Записывает в mask[22] значение mask[1] && mask[2] && mask[5]
1621 Записывает в mask[23] значение mask[1] && mask[2] && mask[4]
1623 Записывает в mask[24] значение mask[0] && mask[2] && mask[4]
1625 Записывает в mask[25] значение mask[0] && mask[2] && mask[5]
```

<a id="sym-1872938"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::checkNeighbours

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1631 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::checkNeighbours(const Index pos,const typename LeafNodeType::ValueType * data,bool (& mask)[26])
```

AST · строки 1631–1689

```
1633 Операция — using NodeT = LeafNodeType;
1636 Если (mask[5] && Compare::check(data[pos - 1]))
1636   Возвращает true
1638 Если (mask[4] && Compare::check(data[pos + 1]))
1638   Возвращает true
1640 Если (mask[3] && Compare::check(data[pos - NodeT::DIM]))
1640   Возвращает true
1642 Если (mask[2] && Compare::check(data[pos + NodeT::DIM]))
1642   Возвращает true
1644 Если (mask[1] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM]))
1644   Возвращает true
1646 Если (mask[0] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM]))
1646   Возвращает true
1648 Если (mask[6] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM]))
1648   Возвращает true
1650 Если (mask[7] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM - 1]))
1650   Возвращает true
1652 Если (mask[8] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM + 1]))
1652   Возвращает true
1654 Если (mask[9] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM + 1]))
1654   Возвращает true
1656 Если (mask[10] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM + NodeT::DIM]))
1656   Возвращает true
1658 Если (mask[11] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM + NodeT::DIM]))
1658   Возвращает true
1660 Если (mask[12] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM - NodeT::DIM]))
1660   Возвращает true
1662 Если (mask[13] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM - NodeT::DIM]))
1662   Возвращает true
1664 Если (mask[14] && Compare::check(data[pos - NodeT::DIM + 1]))
1664   Возвращает true
1666 Если (mask[15] && Compare::check(data[pos - NodeT::DIM - 1]))
1666   Возвращает true
1668 Если (mask[16] && Compare::check(data[pos + NodeT::DIM + 1]))
1668   Возвращает true
1670 Если (mask[17] && Compare::check(data[pos + NodeT::DIM - 1]))
1670   Возвращает true
1672 Если (mask[18] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM - NodeT::DIM - 1]))
1672   Возвращает true
1674 Если (mask[19] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM - NodeT::DIM + 1]))
1674   Возвращает true
1676 Если (mask[20] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM - NodeT::DIM + 1]))
1676   Возвращает true
1678 Если (mask[21] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM - NodeT::DIM - 1]))
1678   Возвращает true
1680 Если (mask[22] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM + NodeT::DIM - 1]))
1680   Возвращает true
1682 Если (mask[23] && Compare::check(data[pos - NodeT::DIM * NodeT::DIM + NodeT::DIM + 1]))
1682   Возвращает true
1684 Если (mask[24] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM + NodeT::DIM + 1]))
1684   Возвращает true
1686 Если (mask[25] && Compare::check(data[pos + NodeT::DIM * NodeT::DIM + NodeT::DIM - 1]))
1686   Возвращает true
1688 Возвращает false
```

<a id="sym-1872939"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::checkNeighbours

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1694 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::checkNeighbours(const Coord & ijk,AccessorType & acc,bool (& mask)[26])
```

AST · строки 1694–1703

```
1696 Цикл — for (Int32 m = 0; m < 26; ++m)
1697   Если (!mask[m] && Compare::check(acc.getValue(ijk + util::COORD_OFFSETS[m])))
1698     Возвращает true
1702 Возвращает false
```

<a id="sym-1872940"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ValidateIntersectingVoxels::IsNegative::check

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1712 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ValidateIntersectingVoxels::IsNegative::check(const ValueType v)
```

AST · строки 1712–1712

```
1712 Возвращает v < ValueType(0.0)
```

<a id="sym-1872941"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ValidateIntersectingVoxels::ValidateIntersectingVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1714 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ValidateIntersectingVoxels::ValidateIntersectingVoxels(TreeType & tree,std::vector<LeafNodeType * > & nodes)
```

AST · строки 1714–1718

```
1715 Инициализирует — : mTree(&tree) , mNodes(nodes.empty() ? nullptr : &nodes[0])
1717 Пустое тело функции.
```

<a id="sym-1872942"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ValidateIntersectingVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1720 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ValidateIntersectingVoxels::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1720–1751

```
1722 Объявляет — tree::ValueAccessor<const TreeType> acc(*mTree);
1723 Объявляет — bool neighbourMask[26];
1725 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1727   Объявляет — LeafNodeType& node = *mNodes[n];
1728   Объявляет — ValueType* data = node.buffer().data();
1730   Объявляет — typename LeafNodeType::ValueOnCIter it;
1731   Цикл — for (it = node.cbeginValueOn(); it; ++it)
1733     Объявляет — const Index pos = it.pos();
1735     Объявляет — ValueType& dist = data[pos];
1736     Если (dist < 0.0 || dist > 0.75)
1736       Переходит к следующей итерации — continue;
1739     Вызывает maskNodeInternalNeighbours<LeafNodeType>(pos, neighbourMask)
1741     Объявляет — const bool hasNegativeNeighbour = checkNeighbours<IsNegative, LeafNodeType>(pos, data, neighbourMask) || checkNeighbours<IsNegative>(node.offsetToGlobalCoord(pos), acc, neighbourMask);
1745     Если (!hasNegativeNeighbour)
1747       Записывает в dist значение ValueType(0.75) + Tolerance<ValueType>::epsilon()
```

<a id="sym-1872943"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RemoveSelfIntersectingSurface::Comp::check

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1765 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RemoveSelfIntersectingSurface::Comp::check(const ValueType v)
```

AST · строки 1765–1765

```
1765 Возвращает !(v > ValueType(0.75))
```

<a id="sym-1872944"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RemoveSelfIntersectingSurface::RemoveSelfIntersectingSurface

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1767 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RemoveSelfIntersectingSurface::RemoveSelfIntersectingSurface(std::vector<LeafNodeType * > & nodes,TreeType & distTree,Int32TreeType & indexTree)
```

AST · строки 1767–1773

```
1769 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]) , mDistTree(&distTree) , mIndexTree(&indexTree)
1772 Пустое тело функции.
```

<a id="sym-1872945"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RemoveSelfIntersectingSurface::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1775 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::RemoveSelfIntersectingSurface::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1775–1809

```
1777 Объявляет — tree::ValueAccessor<const TreeType> distAcc(*mDistTree);
1778 Объявляет — tree::ValueAccessor<Int32TreeType> idxAcc(*mIndexTree);
1779 Объявляет — bool neighbourMask[26];
1781 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1783   Объявляет — LeafNodeType& distNode = *mNodes[n];
1784   Объявляет — ValueType* data = distNode.buffer().data();
1786   Объявляет — typename Int32TreeType::LeafNodeType* idxNode = idxAcc.probeLeaf(distNode.origin());
1789   Объявляет — typename LeafNodeType::ValueOnCIter it;
1790   Цикл — for (it = distNode.cbeginValueOn(); it; ++it)
1792     Объявляет — const Index pos = it.pos();
1794     Если (!(data[pos] > 0.75))
1794       Переходит к следующей итерации — continue;
1797     Вызывает maskNodeInternalNeighbours<LeafNodeType>(pos, neighbourMask)
1799     Объявляет — const bool hasBoundaryNeighbour = checkNeighbours<Comp, LeafNodeType>(pos, data, neighbourMask) || checkNeighbours<Comp>(distNode.offsetToGlobalCoord(pos),distAcc,neighbourMask);
1803     Если (!hasBoundaryNeighbour)
1804       Вызывает distNode.setValueOff(pos)
1805       Вызывает idxNode->setValueOff(pos)
```

<a id="sym-1872946"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ReleaseChildNodes::ReleaseChildNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1823 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ReleaseChildNodes::ReleaseChildNodes(NodeType ** nodes)
```

AST · строки 1823–1823

```
1823 Инициализирует — : mNodes(nodes)
1823 Пустое тело функции.
```

<a id="sym-1872947"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ReleaseChildNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1825 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ReleaseChildNodes::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 1825–1832

```
1827 Операция — using NodeMaskType = typename NodeType::NodeMaskType;
1829 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
1830   Вызывает const_cast<NodeMaskType&>(mNodes[n]->getChildMask()).setOff()
```

<a id="sym-1872948"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::releaseLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1840 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::releaseLeafNodes(TreeType & tree)
```

AST · строки 1840–1851

```
1842 Операция — using RootNodeType = typename TreeType::RootNodeType;
1843 Операция — using NodeChainType = typename RootNodeType::NodeChainType;
1844 Операция — using InternalNodeType = typename NodeChainType::template Get<1>;
1846 Объявляет — std::vector<InternalNodeType*> nodes;
1847 Вызывает tree.getNodes(nodes)
1849 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), ReleaseChildNodes<InternalNodeType>(nodes.empty() ? nullptr : &nodes[0]))
```

<a id="sym-1872949"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StealUniqueLeafNodes::StealUniqueLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1859 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StealUniqueLeafNodes::StealUniqueLeafNodes(TreeType & lhsTree,TreeType & rhsTree,std::vector<LeafNodeType * > & overlappingNodes)
```

AST · строки 1859–1865

```
1861 Инициализирует — : mLhsTree(&lhsTree) , mRhsTree(&rhsTree) , mNodes(&overlappingNodes)
1864 Пустое тело функции.
```

<a id="sym-1872950"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StealUniqueLeafNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1867 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::StealUniqueLeafNodes::operator ()() const
```

AST · строки 1867–1885

```
1869 Объявляет — std::vector<LeafNodeType*> rhsLeafNodes;
1871 Вызывает rhsLeafNodes.reserve(mRhsTree->leafCount())
1874 Вызывает mRhsTree->stealNodes(rhsLeafNodes)
1876 Объявляет — tree::ValueAccessor<TreeType> acc(*mLhsTree);
1878 Цикл — for (size_t n = 0, N = rhsLeafNodes.size(); n < N; ++n)
1879   Если (!acc.probeLeaf(rhsLeafNodes[n]->origin()))
1880     Вызывает acc.addLeaf(rhsLeafNodes[n])
1881   Иначе
1882     Вызывает mNodes->push_back(rhsLeafNodes[n])
```

<a id="sym-1872951"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::combineData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1896 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::combineData(DistTreeType & lhsDist,IndexTreeType & lhsIdx,DistTreeType & rhsDist,IndexTreeType & rhsIdx)
```

AST · строки 1896–1917

```
1899 Операция — using DistLeafNodeType = typename DistTreeType::LeafNodeType;
1900 Операция — using IndexLeafNodeType = typename IndexTreeType::LeafNodeType;
1902 Объявляет — std::vector<DistLeafNodeType*> overlappingDistNodes;
1903 Объявляет — std::vector<IndexLeafNodeType*> overlappingIdxNodes;
1906 Объявляет — tbb::task_group tasks;
1907 Вызывает tasks.run(StealUniqueLeafNodes<DistTreeType>(lhsDist, rhsDist, overlappingDistNodes))
1908 Вызывает tasks.run(StealUniqueLeafNodes<IndexTreeType>(lhsIdx, rhsIdx, overlappingIdxNodes))
1909 Вызывает tasks.wait()
1912 Если (!overlappingDistNodes.empty() && !overlappingIdxNodes.empty())
1913   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, overlappingDistNodes.size()), CombineLeafNodes<DistTreeType>(lhsDist, lhsIdx, &overlappingDistNodes[0], &overlappingIdxNodes[0]))
```

<a id="sym-1872952"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizationData::VoxelizationData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1939 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizationData::VoxelizationData()
```

AST · строки 1939–1948

```
1940 Инициализирует — : distTree(std::numeric_limits<ValueType>::max()) , distAcc(distTree) , indexTree(Int32(util::INVALID_IDX)) , indexAcc(indexTree) , primIdTree(MaxPrimId) , primIdAcc(primIdTree) , mPrimCount(0)
1947 Пустое тело функции.
```

<a id="sym-1872953"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizationData::getNewPrimId

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 1959 · function

```
unsigned char openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizationData::getNewPrimId()
```

AST · строки 1959–1983

```
1975 Если (mPrimCount == MaxPrimId || primIdTree.leafCount() > 1000)
1976   Записывает в mPrimCount значение 0
1977   Вызывает primIdTree.root().clear()
1978   Вызывает primIdTree.clearAllAccessors()
1979   Вызывает OPENVDB_ASSERT(mPrimCount == 0)
1982 Возвращает mPrimCount++
```

<a id="sym-1872954"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::VoxelizePolygons

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2001 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::VoxelizePolygons(DataTable & dataTable,const MeshDataAdapter & mesh,Interrupter * interrupter=nullptr)
```

AST · строки 2001–2008

```
2004 Инициализирует — : mDataTable(&dataTable) , mMesh(&mesh) , mInterrupter(interrupter)
2007 Пустое тело функции.
```

<a id="sym-1872955"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2010 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2010–2043

```
2012 Объявляет — typename VoxelizationDataType::Ptr& dataPtr = mDataTable->local();
2013 Если (!dataPtr)
2013   Вызывает dataPtr.reset(new VoxelizationDataType())
2015 Объявляет — Triangle prim;
2017 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2019   Если (this->wasInterrupted())
2020     Вызывает thread::cancelGroupExecution()
2021     Выходит из ближайшего цикла или switch — break;
2024   Объявляет — const size_t numVerts = mMesh->vertexCount(n);
2027   Если (numVerts == 3 || numVerts == 4)
2029     Записывает в prim.index значение Int32(n)
2031     Вызывает mMesh->getIndexSpacePoint(n, 0, prim.a)
2032     Вызывает mMesh->getIndexSpacePoint(n, 1, prim.b)
2033     Вызывает mMesh->getIndexSpacePoint(n, 2, prim.c)
2035     Вызывает evalTriangle(prim, *dataPtr)
2037     Если (numVerts == 4)
2038       Вызывает mMesh->getIndexSpacePoint(n, 3, prim.b)
2039       Вызывает evalTriangle(prim, *dataPtr)
```

<a id="sym-1872956"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::wasInterrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2047 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::wasInterrupted() const
```

AST · строки 2047–2047

```
2047 Возвращает mInterrupter && mInterrupter->wasInterrupted()
```

<a id="sym-1872957"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::SubTask::SubTask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2055 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::SubTask::SubTask(const Triangle & prim,DataTable & dataTable,int subdivisionCount,size_t polygonCount,Interrupter * interrupter=nullptr)
```

AST · строки 2055–2064

```
2058 Инициализирует — : mLocalDataTable(&dataTable) , mPrim(prim) , mSubdivisionCount(subdivisionCount) , mPolygonCount(polygonCount) , mInterrupter(interrupter)
2063 Пустое тело функции.
```

<a id="sym-1872958"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::SubTask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2066 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::SubTask::operator ()() const
```

AST · строки 2066–2078

```
2068 Если (mSubdivisionCount <= 0 || mPolygonCount >= POLYGON_LIMIT)
2070   Объявляет — typename VoxelizationDataType::Ptr& dataPtr = mLocalDataTable->local();
2071   Если (!dataPtr)
2071     Вызывает dataPtr.reset(new VoxelizationDataType())
2073   Вызывает voxelizeTriangle(mPrim, *dataPtr, mInterrupter)
2075 Иначе
2075   Если (!(mInterrupter && mInterrupter->wasInterrupted()))
2076     Вызывает spawnTasks(mPrim, *mLocalDataTable, mSubdivisionCount, mPolygonCount, mInterrupter)
```

<a id="sym-1872959"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::evalSubdivisionCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2087 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::evalSubdivisionCount(const Triangle & prim)
```

AST · строки 2087–2099

```
2089 Объявляет — const double ax = prim.a[0], bx = prim.b[0], cx = prim.c[0];
2090 Объявляет — const double dx = std::max(ax, std::max(bx, cx)) - std::min(ax, std::min(bx, cx));
2092 Объявляет — const double ay = prim.a[1], by = prim.b[1], cy = prim.c[1];
2093 Объявляет — const double dy = std::max(ay, std::max(by, cy)) - std::min(ay, std::min(by, cy));
2095 Объявляет — const double az = prim.a[2], bz = prim.b[2], cz = prim.c[2];
2096 Объявляет — const double dz = std::max(az, std::max(bz, cz)) - std::min(az, std::min(bz, cz));
2098 Возвращает int(std::max(dx, std::max(dy, dz)) / double(TreeType::LeafNodeType::DIM * 2))
```

<a id="sym-1872960"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::evalTriangle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2101 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::evalTriangle(const Triangle & prim,VoxelizationDataType & data) const
```

AST · строки 2101–2112

```
2103 Объявляет — const size_t polygonCount = mMesh->polygonCount();
2104 Объявляет — const int subdivisionCount = polygonCount < SubTask::POLYGON_LIMIT ? evalSubdivisionCount(prim) : 0;
2107 Если (subdivisionCount <= 0)
2108   Вызывает voxelizeTriangle(prim, data, mInterrupter)
2109 Иначе
2110   Вызывает spawnTasks(prim, *mDataTable, subdivisionCount, polygonCount, mInterrupter)
```

<a id="sym-1872961"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::spawnTasks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2114 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::spawnTasks(const Triangle & mainPrim,DataTable & dataTable,int subdivisionCount,size_t polygonCount,Interrupter * const interrupter)
```

AST · строки 2114–2154

```
2121 Обновляет subdivisionCount операцией -= с 1
2122 Обновляет polygonCount операцией *= с 4
2124 Объявляет — tbb::task_group tasks;
2126 Объявляет — const Vec3d ac = (mainPrim.a + mainPrim.c) * 0.5;
2127 Объявляет — const Vec3d bc = (mainPrim.b + mainPrim.c) * 0.5;
2128 Объявляет — const Vec3d ab = (mainPrim.a + mainPrim.b) * 0.5;
2130 Объявляет — Triangle prim;
2131 Записывает в prim.index значение mainPrim.index
2133 Записывает в prim.a значение mainPrim.a
2134 Записывает в prim.b значение ab
2135 Записывает в prim.c значение ac
2136 Вызывает tasks.run(SubTask(prim, dataTable, subdivisionCount, polygonCount, interrupter))
2138 Записывает в prim.a значение ab
2139 Записывает в prim.b значение bc
2140 Записывает в prim.c значение ac
2141 Вызывает tasks.run(SubTask(prim, dataTable, subdivisionCount, polygonCount, interrupter))
2143 Записывает в prim.a значение ab
2144 Записывает в prim.b значение mainPrim.b
2145 Записывает в prim.c значение bc
2146 Вызывает tasks.run(SubTask(prim, dataTable, subdivisionCount, polygonCount, interrupter))
2148 Записывает в prim.a значение ac
2149 Записывает в prim.b значение bc
2150 Записывает в prim.c значение mainPrim.c
2151 Вызывает tasks.run(SubTask(prim, dataTable, subdivisionCount, polygonCount, interrupter))
2153 Вызывает tasks.wait()
```

<a id="sym-1872962"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::voxelizeTriangle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2156 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::voxelizeTriangle(const Triangle & prim,VoxelizationDataType & data,Interrupter * const interrupter)
```

AST · строки 2156–2190

```
2158 Объявляет — std::deque<Coord> coordList;
2159 Объявляет — Coord ijk, nijk;
2161 Записывает в ijk значение Coord::floor(prim.a)
2162 Вызывает coordList.push_back(ijk)
2167 Вызывает updateDistance(ijk, prim, data)
2169 Объявляет — unsigned char primId = data.getNewPrimId();
2170 Вызывает data.primIdAcc.setValueOnly(ijk, primId)
2172 Цикл с условием — while (!coordList.empty())
2173   Если (interrupter && interrupter->wasInterrupted())
2174     Вызывает thread::cancelGroupExecution()
2175     Выходит из ближайшего цикла или switch — break;
2177   Цикл — for (Int32 pass = 0; pass < 1048576 && !coordList.empty(); ++pass)
2178     Записывает в ijk значение coordList.back()
2179     Вызывает coordList.pop_back()
2181     Цикл — for (Int32 i = 0; i < 26; ++i)
2182       Записывает в nijk значение ijk + util::COORD_OFFSETS[i]
2183       Если (primId != data.primIdAcc.getValue(nijk))
2184         Вызывает data.primIdAcc.setValueOnly(nijk, primId)
2185         Если (updateDistance(nijk, prim, data))
2185           Вызывает coordList.push_back(nijk)
```

<a id="sym-1872963"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::updateDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2192 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::VoxelizePolygons::updateDistance(const Coord & ijk,const Triangle & prim,VoxelizationDataType & data)
```

AST · строки 2192–2218

```
2194 Объявляет — Vec3d uvw, voxelCenter(ijk[0], ijk[1], ijk[2]);
2196 Операция — using ValueType = typename TreeType::ValueType;
2198 Объявляет — const ValueType dist = ValueType((voxelCenter - closestPointOnTriangleToPoint(prim.a, prim.c, prim.b, voxelCenter, uvw)).lengthSqr());
2203 Если (std::isnan(dist))
2204   Возвращает false
2206 Объявляет — const ValueType oldDist = data.distAcc.getValue(ijk);
2208 Если (dist < oldDist)
2209   Вызывает data.distAcc.setValue(ijk, dist)
2210   Вызывает data.indexAcc.setValue(ijk, prim.index)
2211 Иначе
2211   Если (math::isExactlyEqual(dist, oldDist))
2214     Вызывает data.indexAcc.setValueOnly(ijk, std::min(prim.index, data.indexAcc.getValue(ijk)))
2217 Возвращает !(dist > 0.75)
```

<a id="sym-1872964"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::DiffLeafNodeMask::DiffLeafNodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2238 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::DiffLeafNodeMask::DiffLeafNodeMask(const TreeType & rhsTree,std::vector<BoolLeafNodeType * > & lhsNodes)
```

AST · строки 2238–2242

```
2240 Инициализирует — : mRhsTree(&rhsTree), mLhsNodes(lhsNodes.empty() ? nullptr : &lhsNodes[0])
2241 Пустое тело функции.
```

<a id="sym-1872965"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::DiffLeafNodeMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2244 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::DiffLeafNodeMask::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2244–2255

```
2246 Объявляет — tree::ValueAccessor<const TreeType> acc(*mRhsTree);
2248 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2250   Объявляет — BoolLeafNodeType* lhsNode = mLhsNodes[n];
2251   Объявляет — const LeafNodeType* rhsNode = acc.probeConstLeaf(lhsNode->origin());
2253   Если (rhsNode)
2253     Вызывает lhsNode->topologyDifference(*rhsNode, false)
```

<a id="sym-1872966"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::UnionValueMasks::UnionValueMasks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2266 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::UnionValueMasks::UnionValueMasks(std::vector<LeafNodeTypeA * > & nodesA,std::vector<LeafNodeTypeB * > & nodesB)
```

AST · строки 2266–2270

```
2267 Инициализирует — : mNodesA(nodesA.empty() ? nullptr : &nodesA[0]) , mNodesB(nodesB.empty() ? nullptr : &nodesB[0])
2269 Пустое тело функции.
```

<a id="sym-1872967"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::UnionValueMasks::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2272 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::UnionValueMasks::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2272–2276

```
2273 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2274   Вызывает mNodesA[n]->topologyUnion(*mNodesB[n])
```

<a id="sym-1872968"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::ConstructVoxelMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2292 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::ConstructVoxelMask(BoolTreeType & maskTree,const TreeType & tree,std::vector<LeafNodeType * > & nodes)
```

AST · строки 2292–2299

```
2294 Инициализирует — : mTree(&tree) , mNodes(nodes.empty() ? nullptr : &nodes[0]) , mLocalMaskTree(false) , mMaskTree(&maskTree)
2298 Пустое тело функции.
```

<a id="sym-1872969"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::ConstructVoxelMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2301 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::ConstructVoxelMask(ConstructVoxelMask & rhs,tbb::split)
```

AST · строки 2301–2307

```
2302 Инициализирует — : mTree(rhs.mTree) , mNodes(rhs.mNodes) , mLocalMaskTree(false) , mMaskTree(&mLocalMaskTree)
2306 Пустое тело функции.
```

<a id="sym-1872970"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2309 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 2309–2383

```
2311 Операция — using Iterator = typename LeafNodeType::ValueOnCIter;
2313 Объявляет — tree::ValueAccessor<const TreeType> acc(*mTree);
2314 Объявляет — tree::ValueAccessor<BoolTreeType> maskAcc(*mMaskTree);
2316 Объявляет — Coord ijk, nijk, localCorod;
2317 Объявляет — Index pos, npos;
2319 Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
2321   Объявляет — LeafNodeType& node = *mNodes[n];
2323   Объявляет — CoordBBox bbox = node.getNodeBoundingBox();
2324   Вызывает bbox.expand(-1)
2326   Объявляет — BoolLeafNodeType& maskNode = *maskAcc.touchLeaf(node.origin());
2328   Цикл — for (Iterator it = node.cbeginValueOn(); it; ++it)
2329     Записывает в ijk значение it.getCoord()
2330     Записывает в pos значение it.pos()
2332     Записывает в localCorod значение LeafNodeType::offsetToLocalCoord(pos)
2334     Если (localCorod[2] < int(LeafNodeType::DIM - 1))
2335       Записывает в npos значение pos + 1
2336       Если (!node.isValueOn(npos))
2336         Вызывает maskNode.setValueOn(npos)
2337     Иначе
2338       Записывает в nijk значение ijk.offsetBy(0, 0, 1)
2339       Если (!acc.isValueOn(nijk))
2339         Вызывает maskAcc.setValueOn(nijk)
2342     Если (localCorod[2] > 0)
2343       Записывает в npos значение pos - 1
2344       Если (!node.isValueOn(npos))
2344         Вызывает maskNode.setValueOn(npos)
2345     Иначе
2346       Записывает в nijk значение ijk.offsetBy(0, 0, -1)
2347       Если (!acc.isValueOn(nijk))
2347         Вызывает maskAcc.setValueOn(nijk)
2350     Если (localCorod[1] < int(LeafNodeType::DIM - 1))
2351       Записывает в npos значение pos + LeafNodeType::DIM
2352       Если (!node.isValueOn(npos))
2352         Вызывает maskNode.setValueOn(npos)
2353     Иначе
2354       Записывает в nijk значение ijk.offsetBy(0, 1, 0)
2355       Если (!acc.isValueOn(nijk))
2355         Вызывает maskAcc.setValueOn(nijk)
2358     Если (localCorod[1] > 0)
2359       Записывает в npos значение pos - LeafNodeType::DIM
2360       Если (!node.isValueOn(npos))
2360         Вызывает maskNode.setValueOn(npos)
2361     Иначе
2362       Записывает в nijk значение ijk.offsetBy(0, -1, 0)
2363       Если (!acc.isValueOn(nijk))
2363         Вызывает maskAcc.setValueOn(nijk)
2366     Если (localCorod[0] < int(LeafNodeType::DIM - 1))
2367       Записывает в npos значение pos + LeafNodeType::DIM * LeafNodeType::DIM
2368       Если (!node.isValueOn(npos))
2368         Вызывает maskNode.setValueOn(npos)
2369     Иначе
2370       Записывает в nijk значение ijk.offsetBy(1, 0, 0)
2371       Если (!acc.isValueOn(nijk))
2371         Вызывает maskAcc.setValueOn(nijk)
2374     Если (localCorod[0] > 0)
2375       Записывает в npos значение pos - LeafNodeType::DIM * LeafNodeType::DIM
2376       Если (!node.isValueOn(npos))
2376         Вызывает maskNode.setValueOn(npos)
2377     Иначе
2378       Записывает в nijk значение ijk.offsetBy(-1, 0, 0)
2379       Если (!acc.isValueOn(nijk))
2379         Вызывает maskAcc.setValueOn(nijk)
```

<a id="sym-1872971"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2385 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ConstructVoxelMask::join(ConstructVoxelMask & rhs)
```

Передаёт управление mMaskTree->merge с аргументами *rhs.mMaskTree. Сам вызов записан как отдельная инструкция.

AST · строки 2385–2385

```
2385 Вызывает mMaskTree->merge(*rhs.mMaskTree)
```

<a id="sym-1872972"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::Fragment::Fragment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2413 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::Fragment::Fragment()
```

AST · строки 2413–2413

```
2413 Инициализирует — : idx(0), x(0), y(0), z(0), dist(0.0)
2413 Пустое тело функции.
```

<a id="sym-1872973"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::Fragment::Fragment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2415 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::Fragment::Fragment(Int32 idx_,Int32 x_,Int32 y_,Int32 z_,ValueType dist_)
```

AST · строки 2415–2418

```
2416 Инициализирует — : idx(idx_), x(x_), y(y_), z(z_), dist(dist_)
2417 Пустое тело функции.
```

<a id="sym-1872974"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::Fragment::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2420 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::Fragment::operator <(const Fragment & rhs) const
```

Результат определяет оператор < для левого операнда idx и правого операнда rhs.idx.

AST · строки 2420–2420

```
2420 Возвращает idx < rhs.idx
```

<a id="sym-1872975"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::ExpandNarrowband

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2425 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::ExpandNarrowband(std::vector<BoolLeafNodeType * > & maskNodes,BoolTreeType & maskTree,TreeType & distTree,Int32TreeType & indexTree,const MeshDataAdapter & mesh,ValueType exteriorBandWidth,ValueType interiorBandWidth,ValueType voxelSize)
```

AST · строки 2425–2448

```
2434 Инициализирует — : mMaskNodes(maskNodes.empty() ? nullptr : &maskNodes[0]) , mMaskTree(&maskTree) , mDistTree(&distTree) , mIndexTree(&indexTree) , mMesh(&mesh) , mNewMaskTree(false) , mDistNodes() , mUpdatedDistNodes() , mIndexNodes() , mUpdatedIndexNodes() , mExteriorBandWidth(exteriorBandWidth) , mInteriorBandWidth(interiorBandWidth) , mVoxelSize(voxelSize)
2447 Пустое тело функции.
```

<a id="sym-1872976"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::ExpandNarrowband

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2450 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::ExpandNarrowband(const ExpandNarrowband & rhs,tbb::split)
```

AST · строки 2450–2465

```
2451 Инициализирует — : mMaskNodes(rhs.mMaskNodes) , mMaskTree(rhs.mMaskTree) , mDistTree(rhs.mDistTree) , mIndexTree(rhs.mIndexTree) , mMesh(rhs.mMesh) , mNewMaskTree(false) , mDistNodes() , mUpdatedDistNodes() , mIndexNodes() , mUpdatedIndexNodes() , mExteriorBandWidth(rhs.mExteriorBandWidth) , mInteriorBandWidth(rhs.mInteriorBandWidth) , mVoxelSize(rhs.mVoxelSize)
2464 Пустое тело функции.
```

<a id="sym-1872977"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2467 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::join(ExpandNarrowband & rhs)
```

AST · строки 2467–2479

```
2469 Вызывает mDistNodes.insert(mDistNodes.end(), rhs.mDistNodes.begin(), rhs.mDistNodes.end())
2470 Вызывает mIndexNodes.insert(mIndexNodes.end(), rhs.mIndexNodes.begin(), rhs.mIndexNodes.end())
2472 Вызывает mUpdatedDistNodes.insert(mUpdatedDistNodes.end(), rhs.mUpdatedDistNodes.begin(), rhs.mUpdatedDistNodes.end())
2475 Вызывает mUpdatedIndexNodes.insert(mUpdatedIndexNodes.end(), rhs.mUpdatedIndexNodes.begin(), rhs.mUpdatedIndexNodes.end())
2478 Вызывает mNewMaskTree.merge(rhs.mNewMaskTree)
```

<a id="sym-1872978"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2481 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 2481–2604

```
2483 Объявляет — tree::ValueAccessor<BoolTreeType> newMaskAcc(mNewMaskTree);
2484 Объявляет — tree::ValueAccessor<TreeType> distAcc(*mDistTree);
2485 Объявляет — tree::ValueAccessor<Int32TreeType> indexAcc(*mIndexTree);
2487 Объявляет — std::vector<Fragment> fragments;
2488 Вызывает fragments.reserve(256)
2490 Объявляет — std::unique_ptr<LeafNodeType> newDistNodePt;
2491 Объявляет — std::unique_ptr<Int32LeafNodeType> newIndexNodePt;
2493 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2495   Объявляет — BoolLeafNodeType& maskNode = *mMaskNodes[n];
2496   Если (maskNode.isEmpty())
2496     Переходит к следующей итерации — continue;
2500   Объявляет — const Coord& origin = maskNode.origin();
2502   Объявляет — LeafNodeType * distNodePt = distAcc.probeLeaf(origin);
2503   Объявляет — Int32LeafNodeType * indexNodePt = indexAcc.probeLeaf(origin);
2505   Вызывает OPENVDB_ASSERT(!distNodePt == !indexNodePt)
2507   Объявляет — bool usingNewNodes = false;
2509   Если (!distNodePt && !indexNodePt)
2511     Объявляет — const ValueType backgroundDist = distAcc.getValue(origin);
2513     Если (!newDistNodePt.get() && !newIndexNodePt.get())
2514       Вызывает newDistNodePt.reset(new LeafNodeType(origin, backgroundDist))
2515       Вызывает newIndexNodePt.reset(new Int32LeafNodeType(origin, indexAcc.getValue(origin)))
2516     Иначе
2518       Если ((backgroundDist < ValueType(0.0)) != (newDistNodePt->getValue(0) < ValueType(0.0)))
2520         Вызывает newDistNodePt->buffer().fill(backgroundDist)
2523       Вызывает newDistNodePt->setOrigin(origin)
2524       Вызывает newIndexNodePt->setOrigin(origin)
2527     Записывает в distNodePt значение newDistNodePt.get()
2528     Записывает в indexNodePt значение newIndexNodePt.get()
2530     Записывает в usingNewNodes значение true
2536   Объявляет — CoordBBox bbox(Coord::max(), Coord::min());
2537   Цикл — for (typename BoolLeafNodeType::ValueOnIter it = maskNode.beginValueOn(); it; ++it)
2538     Вызывает bbox.expand(it.getCoord())
2541   Вызывает bbox.expand(1)
2543   Вызывает gatherFragments(fragments, bbox, distAcc, indexAcc)
2548   Записывает в bbox значение maskNode.getNodeBoundingBox()
2549   Объявляет — NodeMaskType mask;
2550   Объявляет — bool updatedLeafNodes = false;
2552   Цикл — for (typename BoolLeafNodeType::ValueOnIter it = maskNode.beginValueOn(); it; ++it)
2554     Объявляет — const Coord ijk = it.getCoord();
2556     Если (updateVoxel(ijk, 5, fragments, *distNodePt, *indexNodePt, &updatedLeafNodes))
2558       Цикл — for (Int32 i = 0; i < 6; ++i)
2559         Объявляет — const Coord nijk = ijk + util::COORD_OFFSETS[i];
2560         Если (bbox.isInside(nijk))
2561           Вызывает mask.setOn(BoolLeafNodeType::coordToOffset(nijk))
2562         Иначе
2563           Вызывает newMaskAcc.setValueOn(nijk)
2567       Цикл — for (Int32 i = 6; i < 26; ++i)
2568         Объявляет — const Coord nijk = ijk + util::COORD_OFFSETS[i];
2569         Если (bbox.isInside(nijk))
2570           Вызывает mask.setOn(BoolLeafNodeType::coordToOffset(nijk))
2576   Если (updatedLeafNodes)
2579     Обновляет mask операцией -= с indexNodePt->getValueMask()
2581     Цикл — for (typename NodeMaskType::OnIterator it = mask.beginOn(); it; ++it)
2583       Объявляет — const Index pos = it.pos();
2584       Объявляет — const Coord ijk = maskNode.origin() + LeafNodeType::offsetToLocalCoord(pos);
2586       Если (updateVoxel(ijk, 6, fragments, *distNodePt, *indexNodePt))
2587         Цикл — for (Int32 i = 0; i < 6; ++i)
2588           Вызывает newMaskAcc.setValueOn(ijk + util::COORD_OFFSETS[i])
2594     Если (usingNewNodes)
2595       Вызывает newDistNodePt->topologyUnion(*newIndexNodePt)
2596       Вызывает mDistNodes.push_back(newDistNodePt.release())
2597       Вызывает mIndexNodes.push_back(newIndexNodePt.release())
2598     Иначе
2599       Вызывает mUpdatedDistNodes.push_back(distNodePt)
2600       Вызывает mUpdatedIndexNodes.push_back(indexNodePt)
```

<a id="sym-1872979"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::newMaskTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2608 · function

```
BoolTreeType & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::newMaskTree()
```

Границы Ctags · строки 2608–2608

```
2608 Возвращает mNewMaskTree
```

<a id="sym-1872980"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::newDistNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2610 · function

```
std::vector<LeafNodeType * > & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::newDistNodes()
```

Границы Ctags · строки 2610–2610

```
2610 Возвращает mDistNodes
```

<a id="sym-1872981"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::updatedDistNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2611 · function

```
std::vector<LeafNodeType * > & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::updatedDistNodes()
```

Границы Ctags · строки 2611–2611

```
2611 Возвращает mUpdatedDistNodes
```

<a id="sym-1872982"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::newIndexNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2613 · function

```
std::vector<Int32LeafNodeType * > & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::newIndexNodes()
```

Границы Ctags · строки 2613–2613

```
2613 Возвращает mIndexNodes
```

<a id="sym-1872983"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::updatedIndexNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2614 · function

```
std::vector<Int32LeafNodeType * > & openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::updatedIndexNodes()
```

Границы Ctags · строки 2614–2614

```
2614 Возвращает mUpdatedIndexNodes
```

<a id="sym-1872984"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::gatherFragments

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2620 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::gatherFragments(std::vector<Fragment> & fragments,const CoordBBox & bbox,tree::ValueAccessor<TreeType> & distAcc,tree::ValueAccessor<Int32TreeType> & indexAcc)
```

AST · строки 2620–2644

```
2623 Вызывает fragments.clear()
2624 Объявляет — const Coord nodeMin = bbox.min() & ~(LeafNodeType::DIM - 1);
2625 Объявляет — const Coord nodeMax = bbox.max() & ~(LeafNodeType::DIM - 1);
2627 Объявляет — CoordBBox region;
2628 Объявляет — Coord ijk;
2630 Цикл — for (ijk[0] = nodeMin[0]; ijk[0] <= nodeMax[0]; ijk[0] += LeafNodeType::DIM)
2631   Цикл — for (ijk[1] = nodeMin[1]; ijk[1] <= nodeMax[1]; ijk[1] += LeafNodeType::DIM)
2632     Цикл — for (ijk[2] = nodeMin[2]; ijk[2] <= nodeMax[2]; ijk[2] += LeafNodeType::DIM)
2633       Если (LeafNodeType* distleaf = distAcc.probeLeaf(ijk))
2634         Записывает в region.min() значение Coord::maxComponent(bbox.min(), ijk)
2635         Записывает в region.max() значение Coord::minComponent(bbox.max(), ijk.offsetBy(LeafNodeType::DIM - 1))
2637         Вызывает gatherFragments(fragments, region, *distleaf, *indexAcc.probeLeaf(ijk))
2643 Вызывает std::sort(fragments.begin(), fragments.end())
```

<a id="sym-1872985"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::gatherFragments

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2647 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::gatherFragments(std::vector<Fragment> & fragments,const CoordBBox & bbox,const LeafNodeType & distLeaf,const Int32LeafNodeType & idxLeaf) const
```

AST · строки 2647–2666

```
2650 Объявляет — const typename LeafNodeType::NodeMaskType& mask = distLeaf.getValueMask();
2651 Объявляет — const ValueType* distData = distLeaf.buffer().data();
2652 Объявляет — const Int32* idxData = idxLeaf.buffer().data();
2654 Цикл — for (int x = bbox.min()[0]; x <= bbox.max()[0]; ++x)
2655   Объявляет — const Index xPos = (x & (LeafNodeType::DIM - 1u)) << (2 * LeafNodeType::LOG2DIM);
2656   Цикл — for (int y = bbox.min()[1]; y <= bbox.max()[1]; ++y)
2657     Объявляет — const Index yPos = xPos + ((y & (LeafNodeType::DIM - 1u)) << LeafNodeType::LOG2DIM);
2658     Цикл — for (int z = bbox.min()[2]; z <= bbox.max()[2]; ++z)
2659       Объявляет — const Index pos = yPos + (z & (LeafNodeType::DIM - 1u));
2660       Если (mask.isOn(pos))
2661         Вызывает fragments.push_back(Fragment(idxData[pos],x,y,z, std::abs(distData[pos])))
```

<a id="sym-1872986"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::computeDistance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2671 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::computeDistance(const Coord & ijk,const Int32 manhattanLimit,const std::vector<Fragment> & fragments,Int32 & closestPrimIdx) const
```

AST · строки 2671–2719

```
2674 Объявляет — Vec3d a, b, c, uvw, voxelCenter(ijk[0], ijk[1], ijk[2]);
2675 Объявляет — double primDist, tmpDist, dist = std::numeric_limits<double>::max();
2676 Объявляет — Int32 lastIdx = Int32(util::INVALID_IDX);
2678 Цикл — for (size_t n = 0, N = fragments.size(); n < N; ++n)
2680   Объявляет — const Fragment& fragment = fragments[n];
2681   Если (lastIdx == fragment.idx)
2681     Переходит к следующей итерации — continue;
2683   Объявляет — const Int32 dx = std::abs(fragment.x - ijk[0]);
2684   Объявляет — const Int32 dy = std::abs(fragment.y - ijk[1]);
2685   Объявляет — const Int32 dz = std::abs(fragment.z - ijk[2]);
2687   Объявляет — const Int32 manhattan = dx + dy + dz;
2688   Если (manhattan > manhattanLimit)
2688     Переходит к следующей итерации — continue;
2690   Записывает в lastIdx значение fragment.idx
2692   Объявляет — const size_t polygon = size_t(lastIdx);
2694   Вызывает mMesh->getIndexSpacePoint(polygon, 0, a)
2695   Вызывает mMesh->getIndexSpacePoint(polygon, 1, b)
2696   Вызывает mMesh->getIndexSpacePoint(polygon, 2, c)
2698   Записывает в primDist значение (voxelCenter - closestPointOnTriangleToPoint(a, c, b, voxelCenter, uvw)).lengthSqr()
2702   Если (4 == mMesh->vertexCount(polygon))
2704     Вызывает mMesh->getIndexSpacePoint(polygon, 3, b)
2706     Записывает в tmpDist значение (voxelCenter - closestPointOnTriangleToPoint( a, b, c, voxelCenter, uvw)).lengthSqr()
2709     Если (tmpDist < primDist)
2709       Записывает в primDist значение tmpDist
2712   Если (primDist < dist)
2713     Записывает в dist значение primDist
2714     Записывает в closestPrimIdx значение lastIdx
2718 Возвращает ValueType(std::sqrt(dist)) * mVoxelSize
```

<a id="sym-1872987"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::updateVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2724 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::ExpandNarrowband::updateVoxel(const Coord & ijk,const Int32 manhattanLimit,const std::vector<Fragment> & fragments,LeafNodeType & distLeaf,Int32LeafNodeType & idxLeaf,bool * updatedLeafNodes=nullptr)
```

AST · строки 2724–2749

```
2728 Объявляет — Int32 closestPrimIdx = 0;
2729 Объявляет — const ValueType distance = computeDistance(ijk, manhattanLimit, fragments, closestPrimIdx);
2731 Объявляет — const Index pos = LeafNodeType::coordToOffset(ijk);
2732 Объявляет — const bool inside = distLeaf.getValue(pos) < ValueType(0.0);
2734 Объявляет — bool activateNeighbourVoxels = false;
2736 Если (!inside && distance < mExteriorBandWidth)
2737   Если (updatedLeafNodes)
2737     Записывает в *updatedLeafNodes значение true
2738   Записывает в activateNeighbourVoxels значение (distance + mVoxelSize) < mExteriorBandWidth
2739   Вызывает distLeaf.setValueOnly(pos, distance)
2740   Вызывает idxLeaf.setValueOn(pos, closestPrimIdx)
2741 Иначе
2741   Если (inside && distance < mInteriorBandWidth)
2742     Если (updatedLeafNodes)
2742       Записывает в *updatedLeafNodes значение true
2743     Записывает в activateNeighbourVoxels значение (distance + mVoxelSize) < mInteriorBandWidth
2744     Вызывает distLeaf.setValueOnly(pos, -distance)
2745     Вызывает idxLeaf.setValueOn(pos, closestPrimIdx)
2748 Возвращает activateNeighbourVoxels
```

<a id="sym-1872988"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::AddNodes::AddNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2773 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::AddNodes::AddNodes(TreeType & tree,std::vector<LeafNodeType * > & nodes)
```

AST · строки 2773–2776

```
2774 Инициализирует — : mTree(&tree) , mNodes(&nodes)
2775 Пустое тело функции.
```

<a id="sym-1872989"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::AddNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2778 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::AddNodes::operator ()() const
```

AST · строки 2778–2784

```
2779 Объявляет — tree::ValueAccessor<TreeType> acc(*mTree);
2780 Объявляет — std::vector<LeafNodeType*>& nodes = *mNodes;
2781 Цикл — for (size_t n = 0, N = nodes.size(); n < N; ++n)
2782   Вызывает acc.addLeaf(nodes[n])
```

<a id="sym-1872990"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::expandNarrowband

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2793 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::expandNarrowband(TreeType & distTree,Int32TreeType & indexTree,BoolTreeType & maskTree,std::vector<typename BoolTreeType::LeafNodeType * > & maskNodes,const MeshDataAdapter & mesh,typename TreeType::ValueType exteriorBandWidth,typename TreeType::ValueType interiorBandWidth,typename TreeType::ValueType voxelSize)
```

AST · строки 2793–2819

```
2803 Объявляет — ExpandNarrowband<TreeType, MeshDataAdapter> expandOp(maskNodes, maskTree, distTree, indexTree, mesh, exteriorBandWidth, interiorBandWidth, voxelSize);
2806 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, maskNodes.size()), expandOp)
2808 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, expandOp.updatedIndexNodes().size()), UnionValueMasks<typename TreeType::LeafNodeType, typename Int32TreeType::LeafNodeType>( expandOp.updatedDistNodes(), expandOp.updatedIndexNodes()))
2812 Объявляет — tbb::task_group tasks;
2813 Вызывает tasks.run(AddNodes<TreeType>(distTree, expandOp.newDistNodes()))
2814 Вызывает tasks.run(AddNodes<Int32TreeType>(indexTree, expandOp.newIndexNodes()))
2815 Вызывает tasks.wait()
2817 Вызывает maskTree.clear()
2818 Вызывает maskTree.merge(expandOp.newMaskTree())
```

<a id="sym-1872991"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformValues::TransformValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2832 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformValues::TransformValues(std::vector<LeafNodeType * > & nodes,ValueType voxelSize,bool unsignedDist)
```

AST · строки 2832–2838

```
2834 Инициализирует — : mNodes(&nodes[0]) , mVoxelSize(voxelSize) , mUnsigned(unsignedDist)
2837 Пустое тело функции.
```

<a id="sym-1872992"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2840 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::TransformValues::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2840–2854

```
2842 Объявляет — typename LeafNodeType::ValueOnIter iter;
2844 Объявляет — const bool udf = mUnsigned;
2845 Объявляет — const ValueType w[2] = { -mVoxelSize, mVoxelSize };
2847 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2849   Цикл — for (iter = mNodes[n]->beginValueOn(); iter; ++iter)
2850     Объявляет — ValueType& val = const_cast<ValueType&>(iter.getValue());
2851     Записывает в val значение w[udf || (val < ValueType(0.0))] * std::sqrt(std::abs(val))
```

<a id="sym-1872993"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::InactivateValues::InactivateValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2870 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::InactivateValues::InactivateValues(std::vector<LeafNodeType * > & nodes,ValueType exBandWidth,ValueType inBandWidth)
```

AST · строки 2870–2876

```
2872 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]) , mExBandWidth(exBandWidth) , mInBandWidth(inBandWidth)
2875 Пустое тело функции.
```

<a id="sym-1872994"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::InactivateValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2878 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::InactivateValues::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2878–2901

```
2880 Объявляет — typename LeafNodeType::ValueOnIter iter;
2881 Объявляет — const ValueType exVal = mExBandWidth;
2882 Объявляет — const ValueType inVal = -mInBandWidth;
2884 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2886   Цикл — for (iter = mNodes[n]->beginValueOn(); iter; ++iter)
2888     Объявляет — ValueType& val = const_cast<ValueType&>(iter.getValue());
2890     Объявляет — const bool inside = val < ValueType(0.0);
2892     Если (inside && !(val > inVal))
2893       Записывает в val значение inVal
2894       Вызывает iter.setValueOff()
2895     Иначе
2895       Если (!inside && !(val < exVal))
2896         Записывает в val значение exVal
2897         Вызывает iter.setValueOff()
```

<a id="sym-1872995"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::OffsetValues::OffsetValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2915 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::OffsetValues::OffsetValues(std::vector<LeafNodeType * > & nodes,ValueType offset)
```

AST · строки 2915–2918

```
2916 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]), mOffset(offset)
2917 Пустое тело функции.
```

<a id="sym-1872996"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::OffsetValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2920 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::OffsetValues::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2920–2933

```
2922 Объявляет — const ValueType offset = mOffset;
2924 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2926   Объявляет — typename LeafNodeType::ValueOnIter iter = mNodes[n]->beginValueOn();
2928   Цикл — for (; iter; ++iter)
2929     Объявляет — ValueType& val = const_cast<ValueType&>(iter.getValue());
2930     Обновляет val операцией += с offset
```

<a id="sym-1872997"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Renormalize::Renormalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2947 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Renormalize::Renormalize(const TreeType & tree,const std::vector<LeafNodeType * > & nodes,ValueType * buffer,ValueType voxelSize)
```

AST · строки 2947–2954

```
2949 Инициализирует — : mTree(&tree) , mNodes(nodes.empty() ? nullptr : &nodes[0]) , mBuffer(buffer) , mVoxelSize(voxelSize)
2953 Пустое тело функции.
```

<a id="sym-1872998"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Renormalize::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 2956 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::Renormalize::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 2956–2994

```
2958 Операция — using Vec3Type = math::Vec3<ValueType>;
2960 Объявляет — tree::ValueAccessor<const TreeType> acc(*mTree);
2962 Объявляет — Coord ijk;
2963 Объявляет — Vec3Type up, down;
2965 Объявляет — const ValueType dx = mVoxelSize, invDx = ValueType(1.0) / mVoxelSize;
2967 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
2969   Объявляет — ValueType* bufferData = &mBuffer[n * LeafNodeType::SIZE];
2971   Объявляет — typename LeafNodeType::ValueOnCIter iter = mNodes[n]->cbeginValueOn();
2972   Цикл — for (; iter; ++iter)
2974     Объявляет — const ValueType phi0 = *iter;
2976     Записывает в ijk значение iter.getCoord()
2978     Записывает в up[0] значение acc.getValue(ijk.offsetBy(1, 0, 0)) - phi0
2979     Записывает в up[1] значение acc.getValue(ijk.offsetBy(0, 1, 0)) - phi0
2980     Записывает в up[2] значение acc.getValue(ijk.offsetBy(0, 0, 1)) - phi0
2982     Записывает в down[0] значение phi0 - acc.getValue(ijk.offsetBy(-1, 0, 0))
2983     Записывает в down[1] значение phi0 - acc.getValue(ijk.offsetBy(0, -1, 0))
2984     Записывает в down[2] значение phi0 - acc.getValue(ijk.offsetBy(0, 0, -1))
2986     Объявляет — const ValueType normSqGradPhi = math::GodunovsNormSqrd(phi0 > 0.0, down, up);
2988     Объявляет — const ValueType diff = math::Sqrt(normSqGradPhi) * invDx - ValueType(1.0);
2989     Объявляет — const ValueType S = phi0 / (math::Sqrt(math::Pow2(phi0) + normSqGradPhi));
2991     Записывает в bufferData[iter.pos()] значение phi0 - dx * S * diff
```

<a id="sym-1872999"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::MinCombine::MinCombine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3011 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::MinCombine::MinCombine(std::vector<LeafNodeType * > & nodes,const ValueType * buffer)
```

AST · строки 3011–3014

```
3012 Инициализирует — : mNodes(nodes.empty() ? nullptr : &nodes[0]), mBuffer(buffer)
3013 Пустое тело функции.
```

<a id="sym-1873000"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::MinCombine::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3016 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::mesh_to_volume_internal::MinCombine::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 3016–3029

```
3018 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
3020   Объявляет — const ValueType* bufferData = &mBuffer[n * LeafNodeType::SIZE];
3022   Объявляет — typename LeafNodeType::ValueOnIter iter = mNodes[n]->beginValueOn();
3024   Цикл — for (; iter; ++iter)
3025     Объявляет — ValueType& val = const_cast<ValueType&>(iter.getValue());
3026     Записывает в val значение std::min(val, bufferData[iter.pos()])
```

