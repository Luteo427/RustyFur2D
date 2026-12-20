# Записи 604001–605000

[По модулям](README.md) · [Предыдущий том](symbols-0604.md) · [Следующий том](symbols-0606.md)

<a id="sym-604001"></a>

## sqlite3PcacheOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17358 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheOpen(int szPage,int szExtra,int bPurgeable,int (* xStress)(void *,PgHdr *),void * pStress,PCache * pToInit)
```

[Разбор связанной реализации](symbols-0606.md#sym-605657)

Комментарий исходника

```
Create a new pager cache.
* Under memory stress, invoke xStress to try to make pages clean.
* Only clean and unpinned pages can be reclaimed.
```

<a id="sym-604002"></a>

## sqlite3PcacheSetPageSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17368 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheSetPageSize(PCache *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605658)

Комментарий исходника

```
Modify the page-size after the cache has been created.
```

<a id="sym-604003"></a>

## sqlite3PcacheSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17373 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheSize(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605656)

Комментарий исходника

```
Return the size in bytes of a PCache object.  Used to preallocate
* storage space.
```

<a id="sym-604004"></a>

## sqlite3PcacheFetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17378 · prototype

```
SQLITE_PRIVATE sqlite3_pcache_page * sqlite3PcacheFetch(PCache *,Pgno,int createFlag)
```

[Разбор связанной реализации](symbols-0606.md#sym-605659)

Комментарий исходника

```
One release per successful fetch.  Page is pinned until released.
* Reference counted.
```

<a id="sym-604005"></a>

## sqlite3PcacheFetchStress

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17379 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheFetchStress(PCache *,Pgno,sqlite3_pcache_page **)
```

[Разбор связанной реализации](symbols-0606.md#sym-605660)

<a id="sym-604006"></a>

## sqlite3PcacheFetchFinish

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17380 · prototype

```
SQLITE_PRIVATE PgHdr * sqlite3PcacheFetchFinish(PCache *,Pgno,sqlite3_pcache_page * pPage)
```

[Разбор связанной реализации](symbols-0606.md#sym-605662)

<a id="sym-604007"></a>

## sqlite3PcacheRelease

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17381 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheRelease(PgHdr *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 59688](symbols-0606.md#sym-605800) · [строка 62777](symbols-0606.md#sym-605854) · [строка 62974](symbols-0606.md#sym-605859) · [строка 62988](symbols-0606.md#sym-605861)

<a id="sym-604008"></a>

## sqlite3PcacheDrop

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17383 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheDrop(PgHdr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605665)

<a id="sym-604009"></a>

## sqlite3PcacheMakeDirty

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17384 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheMakeDirty(PgHdr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605666)

<a id="sym-604010"></a>

## sqlite3PcacheMakeClean

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17385 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheMakeClean(PgHdr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605667)

<a id="sym-604011"></a>

## sqlite3PcacheCleanAll

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17386 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheCleanAll(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605668)

<a id="sym-604012"></a>

## sqlite3PcacheClearWritable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17387 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheClearWritable(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605669)

<a id="sym-604013"></a>

## sqlite3PcacheMove

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17390 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheMove(PgHdr *,Pgno)
```

[Разбор связанной реализации](symbols-0606.md#sym-605671)

Комментарий исходника

```
Change a page number.  Used by incr-vacuum.
```

<a id="sym-604014"></a>

## sqlite3PcacheTruncate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17393 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheTruncate(PCache *,Pgno x)
```

[Разбор связанной реализации](symbols-0606.md#sym-605672)

Комментарий исходника

```
Remove all pages with pgno>x.  Reset the cache if x==0
```

<a id="sym-604015"></a>

## sqlite3PcacheDirtyList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17396 · prototype

```
SQLITE_PRIVATE PgHdr * sqlite3PcacheDirtyList(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605677)

Комментарий исходника

```
Get a list of all dirty pages in the cache, sorted by page number
```

<a id="sym-604016"></a>

## sqlite3PcacheClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17399 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheClose(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605673)

Комментарий исходника

```
Reset and close the cache object
```

<a id="sym-604017"></a>

## sqlite3PcacheClearSyncFlags

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17402 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheClearSyncFlags(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605670)

Комментарий исходника

```
Clear flags from pages of the page cache
```

<a id="sym-604018"></a>

## sqlite3PcacheClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17405 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheClear(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605674)

Комментарий исходника

```
Discard the contents of the cache
```

<a id="sym-604019"></a>

## sqlite3PcacheRefCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17408 · prototype

```
SQLITE_PRIVATE i64 sqlite3PcacheRefCount(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605678)

Комментарий исходника

```
Return the total number of outstanding page references
```

<a id="sym-604020"></a>

## sqlite3PcacheRef

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17411 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheRef(PgHdr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605664)

Комментарий исходника

```
Increment the reference count of an existing page
```

<a id="sym-604021"></a>

## sqlite3PcachePageRefcount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17413 · prototype

```
SQLITE_PRIVATE i64 sqlite3PcachePageRefcount(PgHdr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605679)

<a id="sym-604022"></a>

## sqlite3PcachePagecount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17416 · prototype

```
SQLITE_PRIVATE int sqlite3PcachePagecount(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605680)

Комментарий исходника

```
Return the total number of pages stored in the cache
```

<a id="sym-604023"></a>

## sqlite3PcacheIterateDirty

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17423 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheIterateDirty(PCache * pCache,void (* xIter)(PgHdr *))
```

[Разбор связанной реализации](symbols-0606.md#sym-605688)

Комментарий исходника

```
Iterate through all dirty pages currently stored in the cache. This
* interface is only available if SQLITE_CHECK_PAGES is defined when the
* library is built.
```

<a id="sym-604024"></a>

## sqlite3PcachePageSanity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17428 · prototype

```
SQLITE_PRIVATE int sqlite3PcachePageSanity(PgHdr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605650)

Комментарий исходника

```
Check invariants on a PgHdr object
```

<a id="sym-604025"></a>

## sqlite3PcacheSetCachesize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17437 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheSetCachesize(PCache *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605682)

Комментарий исходника

```
Set and get the suggested cache-size for the specified pager-cache.
*
* If no global maximum is configured, then the system attempts to limit
* the total number of pages cached by purgeable pager-caches to the sum
* of the suggested cache-sizes.
```

<a id="sym-604026"></a>

## sqlite3PcacheGetCachesize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17439 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheGetCachesize(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605681)

<a id="sym-604027"></a>

## sqlite3PcacheSetSpillsize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17447 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheSetSpillsize(PCache *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605683)

Комментарий исходника

```
Set or get the suggested spill-size for the specified pager-cache.
*
* The spill-size is the minimum number of pages in cache before the cache
* will attempt to spill dirty pages by calling xStress.
```

<a id="sym-604028"></a>

## sqlite3PcacheShrink

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17450 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheShrink(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605684)

Комментарий исходника

```
Free up as much memory as possible from the page cache
```

<a id="sym-604029"></a>

## sqlite3PcacheReleaseMemory

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17454 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheReleaseMemory(int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605722)

Комментарий исходника

```
Try to return memory used by the pcache module to the main memory heap
```

<a id="sym-604030"></a>

## sqlite3PcacheStats

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17458 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheStats(int *,int *,int *,int *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605723)

<a id="sym-604031"></a>

## sqlite3PCacheSetDefault

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17461 · prototype

```
SQLITE_PRIVATE void sqlite3PCacheSetDefault(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605719)

<a id="sym-604032"></a>

## sqlite3HeaderSizePcache

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17464 · prototype

```
SQLITE_PRIVATE int sqlite3HeaderSizePcache(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605685)

Комментарий исходника

```
Return the header size
```

<a id="sym-604033"></a>

## sqlite3HeaderSizePcache1

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17465 · prototype

```
SQLITE_PRIVATE int sqlite3HeaderSizePcache1(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605720)

<a id="sym-604034"></a>

## sqlite3PCachePercentDirty

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17468 · prototype

```
SQLITE_PRIVATE int sqlite3PCachePercentDirty(PCache *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605686)

Комментарий исходника

```
Number of dirty pages as a percentage of the configured cache size
```

<a id="sym-604035"></a>

## sqlite3PCacheIsDirty

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17471 · prototype

```
SQLITE_PRIVATE int sqlite3PCacheIsDirty(PCache * pCache)
```

[Разбор связанной реализации](symbols-0606.md#sym-605687)

<a id="sym-604036"></a>

## sqlite3_mutex_held

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17549 · prototype

```
SQLITE_API int sqlite3_mutex_held(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604982)

<a id="sym-604037"></a>

## sqlite3UserAuthTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17778 · prototype

```
SQLITE_PRIVATE int sqlite3UserAuthTable(const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607055)

Комментарий исходника

```
Functions used only by user authorization logic
```

<a id="sym-604038"></a>

## sqlite3UserAuthCheckLogin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17779 · prototype

```
SQLITE_PRIVATE int sqlite3UserAuthCheckLogin(sqlite3 *,const char *,u8 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604039"></a>

## sqlite3UserAuthInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17780 · prototype

```
SQLITE_PRIVATE void sqlite3UserAuthInit(sqlite3 *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 122145](symbols-0608.md#sym-607053)

<a id="sym-604040"></a>

## sqlite3CryptFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17781 · prototype

```
SQLITE_PRIVATE void sqlite3CryptFunc(sqlite3_context *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-604041"></a>

## sqlite3WalkExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20544 · prototype

```
SQLITE_PRIVATE int sqlite3WalkExpr(Walker *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606750)

Комментарий исходника

```
Forward declarations
```

<a id="sym-604042"></a>

## sqlite3WalkExprNN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20545 · prototype

```
SQLITE_PRIVATE int sqlite3WalkExprNN(Walker *,Expr *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109240](symbols-0607.md#sym-606782) · [строка 109285](symbols-0607.md#sym-606783)

<a id="sym-604043"></a>

## sqlite3WalkExprList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20546 · prototype

```
SQLITE_PRIVATE int sqlite3WalkExprList(Walker *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606751)

<a id="sym-604044"></a>

## sqlite3WalkSelect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20547 · prototype

```
SQLITE_PRIVATE int sqlite3WalkSelect(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606755)

<a id="sym-604045"></a>

## sqlite3WalkSelectExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20548 · prototype

```
SQLITE_PRIVATE int sqlite3WalkSelectExpr(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606753)

<a id="sym-604046"></a>

## sqlite3WalkSelectFrom

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20549 · prototype

```
SQLITE_PRIVATE int sqlite3WalkSelectFrom(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606754)

<a id="sym-604047"></a>

## sqlite3ExprWalkNoop

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20550 · prototype

```
SQLITE_PRIVATE int sqlite3ExprWalkNoop(Walker *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606758)

<a id="sym-604048"></a>

## sqlite3SelectWalkNoop

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20551 · prototype

```
SQLITE_PRIVATE int sqlite3SelectWalkNoop(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606759)

<a id="sym-604049"></a>

## sqlite3SelectWalkFail

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20552 · prototype

```
SQLITE_PRIVATE int sqlite3SelectWalkFail(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606866)

<a id="sym-604050"></a>

## sqlite3WalkerDepthIncrease

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20553 · prototype

```
SQLITE_PRIVATE int sqlite3WalkerDepthIncrease(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606756)

<a id="sym-604051"></a>

## sqlite3WalkerDepthDecrease

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20554 · prototype

```
SQLITE_PRIVATE void sqlite3WalkerDepthDecrease(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606757)

<a id="sym-604052"></a>

## sqlite3WalkWinDefnDummyCallback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20555 · prototype

```
SQLITE_PRIVATE void sqlite3WalkWinDefnDummyCallback(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606752)

<a id="sym-604053"></a>

## sqlite3SelectWalkAssert2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20558 · prototype

```
SQLITE_PRIVATE void sqlite3SelectWalkAssert2(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607475)

<a id="sym-604054"></a>

## sqlite3SelectPopWith

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20562 · prototype

```
SQLITE_PRIVATE void sqlite3SelectPopWith(Walker *,Select *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607471)

<a id="sym-604055"></a>

## sqlite3MultiValues

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20702 · prototype

```
SQLITE_PRIVATE Select * sqlite3MultiValues(Parse * pParse,Select * pLeft,ExprList * pRow)
```

[Разбор связанной реализации](symbols-0608.md#sym-607320)

<a id="sym-604056"></a>

## sqlite3MultiValuesEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20703 · prototype

```
SQLITE_PRIVATE void sqlite3MultiValuesEnd(Parse * pParse,Select * pVal)
```

[Разбор связанной реализации](symbols-0608.md#sym-607317)

<a id="sym-604057"></a>

## sqlite3WindowDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20706 · prototype

```
SQLITE_PRIVATE void sqlite3WindowDelete(sqlite3 *,Window *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607810)

<a id="sym-604058"></a>

## sqlite3WindowUnlinkFromSelect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20707 · prototype

```
SQLITE_PRIVATE void sqlite3WindowUnlinkFromSelect(Window *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607809)

<a id="sym-604059"></a>

## sqlite3WindowListDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20708 · prototype

```
SQLITE_PRIVATE void sqlite3WindowListDelete(sqlite3 * db,Window * p)
```

[Разбор связанной реализации](symbols-0608.md#sym-607811)

<a id="sym-604060"></a>

## sqlite3WindowAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20709 · prototype

```
SQLITE_PRIVATE Window * sqlite3WindowAlloc(Parse *,int,int,Expr *,int,Expr *,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607813)

<a id="sym-604061"></a>

## sqlite3WindowAttach

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20710 · prototype

```
SQLITE_PRIVATE void sqlite3WindowAttach(Parse *,Expr *,Window *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607816)

<a id="sym-604062"></a>

## sqlite3WindowLink

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20711 · prototype

```
SQLITE_PRIVATE void sqlite3WindowLink(Select * pSel,Window * pWin)
```

[Разбор связанной реализации](symbols-0608.md#sym-607817)

<a id="sym-604063"></a>

## sqlite3WindowCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20712 · prototype

```
SQLITE_PRIVATE int sqlite3WindowCompare(const Parse *,const Window *,const Window *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607818)

<a id="sym-604064"></a>

## sqlite3WindowCodeInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20713 · prototype

```
SQLITE_PRIVATE void sqlite3WindowCodeInit(Parse *,Select *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607819)

<a id="sym-604065"></a>

## sqlite3WindowCodeStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20714 · prototype

```
SQLITE_PRIVATE void sqlite3WindowCodeStep(Parse *,Select *,WhereInfo *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607835)

<a id="sym-604066"></a>

## sqlite3WindowRewrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20715 · prototype

```
SQLITE_PRIVATE int sqlite3WindowRewrite(Parse *,Select *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607808)

<a id="sym-604067"></a>

## sqlite3WindowUpdate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20716 · prototype

```
SQLITE_PRIVATE void sqlite3WindowUpdate(Parse *,Window *,Window *,FuncDef *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607801)

<a id="sym-604068"></a>

## sqlite3WindowDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20717 · prototype

```
SQLITE_PRIVATE Window * sqlite3WindowDup(sqlite3 * db,Expr * pOwner,Window * p)
```

[Разбор связанной реализации](symbols-0608.md#sym-607832)

<a id="sym-604069"></a>

## sqlite3WindowListDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20718 · prototype

```
SQLITE_PRIVATE Window * sqlite3WindowListDup(sqlite3 * db,Window * p)
```

[Разбор связанной реализации](symbols-0608.md#sym-607833)

<a id="sym-604070"></a>

## sqlite3WindowFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20719 · prototype

```
SQLITE_PRIVATE void sqlite3WindowFunctions(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607799)

<a id="sym-604071"></a>

## sqlite3WindowChain

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20720 · prototype

```
SQLITE_PRIVATE void sqlite3WindowChain(Parse *,Window *,Window *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607815)

<a id="sym-604072"></a>

## sqlite3WindowAssemble

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20721 · prototype

```
SQLITE_PRIVATE Window * sqlite3WindowAssemble(Parse *,Window *,ExprList *,ExprList *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607814)

<a id="sym-604073"></a>

## sqlite3ReportError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20745 · prototype

```
SQLITE_PRIVATE int sqlite3ReportError(int iErr,int lineno,const char * zType)
```

[Разбор связанной реализации](symbols-0608.md#sym-607976)

Комментарий исходника

```
* The SQLITE_*_BKPT macros are substitutes for the error codes with
* the same name but without the _BKPT suffix.  These macros invoke
* routines that report the line-number on which the error originated
* using sqlite3_log().  The routines also provide a convenient place
* to set a debugger breakpoint.
```

<a id="sym-604074"></a>

## sqlite3CorruptError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20746 · prototype

```
SQLITE_PRIVATE int sqlite3CorruptError(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607977)

<a id="sym-604075"></a>

## sqlite3MisuseError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20747 · prototype

```
SQLITE_PRIVATE int sqlite3MisuseError(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607978)

<a id="sym-604076"></a>

## sqlite3CantopenError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20748 · prototype

```
SQLITE_PRIVATE int sqlite3CantopenError(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607979)

<a id="sym-604077"></a>

## sqlite3NomemError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20753 · prototype

```
SQLITE_PRIVATE int sqlite3NomemError(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607981)

<a id="sym-604078"></a>

## sqlite3IoerrnomemError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20754 · prototype

```
SQLITE_PRIVATE int sqlite3IoerrnomemError(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607982)

<a id="sym-604079"></a>

## sqlite3CorruptPgnoError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20762 · prototype

```
SQLITE_PRIVATE int sqlite3CorruptPgnoError(int,Pgno)
```

[Разбор связанной реализации](symbols-0608.md#sym-607980)

<a id="sym-604080"></a>

## sqlite3IsIdChar

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20813 · prototype

```
SQLITE_PRIVATE int sqlite3IsIdChar(u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607871)

<a id="sym-604081"></a>

## sqlite3StrICmp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20818 · prototype

```
SQLITE_PRIVATE int sqlite3StrICmp(const char *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605187)

Комментарий исходника

```
* Internal function prototypes
```

<a id="sym-604082"></a>

## sqlite3Strlen30

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20819 · prototype

```
SQLITE_PRIVATE int sqlite3Strlen30(const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605171)

<a id="sym-604083"></a>

## sqlite3ColumnType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20821 · prototype

```
SQLITE_PRIVATE char * sqlite3ColumnType(Column *,char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605172)

<a id="sym-604084"></a>

## sqlite3MallocInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20824 · prototype

```
SQLITE_PRIVATE int sqlite3MallocInit(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605034)

<a id="sym-604085"></a>

## sqlite3MallocEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20825 · prototype

```
SQLITE_PRIVATE void sqlite3MallocEnd(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605036)

<a id="sym-604086"></a>

## sqlite3Malloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20826 · prototype

```
SQLITE_PRIVATE void * sqlite3Malloc(u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605042)

<a id="sym-604087"></a>

## sqlite3MallocZero

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20827 · prototype

```
SQLITE_PRIVATE void * sqlite3MallocZero(u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605058)

<a id="sym-604088"></a>

## sqlite3DbMallocZero

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20828 · prototype

```
SQLITE_PRIVATE void * sqlite3DbMallocZero(sqlite3 *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605059)

<a id="sym-604089"></a>

## sqlite3DbMallocRaw

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20829 · prototype

```
SQLITE_PRIVATE void * sqlite3DbMallocRaw(sqlite3 *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605061)

<a id="sym-604090"></a>

## sqlite3DbMallocRawNN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20830 · prototype

```
SQLITE_PRIVATE void * sqlite3DbMallocRawNN(sqlite3 *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605062)

<a id="sym-604091"></a>

## sqlite3DbStrDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20831 · prototype

```
SQLITE_PRIVATE char * sqlite3DbStrDup(sqlite3 *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605067)

<a id="sym-604092"></a>

## sqlite3DbStrNDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20832 · prototype

```
SQLITE_PRIVATE char * sqlite3DbStrNDup(sqlite3 *,const char *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605068)

<a id="sym-604093"></a>

## sqlite3DbSpanDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20833 · prototype

```
SQLITE_PRIVATE char * sqlite3DbSpanDup(sqlite3 *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605069)

<a id="sym-604094"></a>

## sqlite3Realloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20834 · prototype

```
SQLITE_PRIVATE void * sqlite3Realloc(void *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605055)

<a id="sym-604095"></a>

## sqlite3DbReallocOrFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20835 · prototype

```
SQLITE_PRIVATE void * sqlite3DbReallocOrFree(sqlite3 *,void *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605066)

<a id="sym-604096"></a>

## sqlite3DbRealloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20836 · prototype

```
SQLITE_PRIVATE void * sqlite3DbRealloc(sqlite3 *,void *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605064)

<a id="sym-604097"></a>

## sqlite3DbFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20837 · prototype

```
SQLITE_PRIVATE void sqlite3DbFree(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605054)

<a id="sym-604098"></a>

## sqlite3DbFreeNN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20838 · prototype

```
SQLITE_PRIVATE void sqlite3DbFreeNN(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605052)

<a id="sym-604099"></a>

## sqlite3DbNNFreeNN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20839 · prototype

```
SQLITE_PRIVATE void sqlite3DbNNFreeNN(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605053)

<a id="sym-604100"></a>

## sqlite3MallocSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20840 · prototype

```
SQLITE_PRIVATE int sqlite3MallocSize(const void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605046)

<a id="sym-604101"></a>

## sqlite3DbMallocSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20841 · prototype

```
SQLITE_PRIVATE int sqlite3DbMallocSize(sqlite3 *,const void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605048)

<a id="sym-604102"></a>

## sqlite3PageMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20842 · prototype

```
SQLITE_PRIVATE void * sqlite3PageMalloc(int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605696)

<a id="sym-604103"></a>

## sqlite3PageFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20843 · prototype

```
SQLITE_PRIVATE void sqlite3PageFree(void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605697)

<a id="sym-604104"></a>

## sqlite3MemSetDefault

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20844 · prototype

```
SQLITE_PRIVATE void sqlite3MemSetDefault(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30608](symbols-0606.md#sym-605034) · [строка 181615](symbols-0608.md#sym-607894)

<a id="sym-604105"></a>

## sqlite3BenignMallocHooks

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20846 · prototype

```
SQLITE_PRIVATE void sqlite3BenignMallocHooks(void (*)(void),void (*)(void))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185343](symbols-0608.md#sym-607988)

<a id="sym-604106"></a>

## sqlite3HeapNearlyFull

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20848 · prototype

```
SQLITE_PRIVATE int sqlite3HeapNearlyFull(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605035)

<a id="sym-604107"></a>

## sqlite3MemGetMemsys5

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20874 · prototype

```
SQLITE_PRIVATE const sqlite3_mem_methods * sqlite3MemGetMemsys5(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604962)

<a id="sym-604108"></a>

## sqlite3MemGetMemsys3

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20878 · prototype

```
SQLITE_PRIVATE const sqlite3_mem_methods * sqlite3MemGetMemsys3(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604946)

<a id="sym-604109"></a>

## sqlite3DefaultMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20883 · prototype

```
SQLITE_PRIVATE sqlite3_mutex_methods const * sqlite3DefaultMutex(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-604110"></a>

## sqlite3NoopMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20884 · prototype

```
SQLITE_PRIVATE sqlite3_mutex_methods const * sqlite3NoopMutex(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 29549](symbols-0606.md#sym-605002)

<a id="sym-604111"></a>

## sqlite3MutexAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20885 · prototype

```
SQLITE_PRIVATE sqlite3_mutex * sqlite3MutexAlloc(int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604977)

<a id="sym-604112"></a>

## sqlite3MutexInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20886 · prototype

```
SQLITE_PRIVATE int sqlite3MutexInit(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604974)

<a id="sym-604113"></a>

## sqlite3MutexEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20887 · prototype

```
SQLITE_PRIVATE int sqlite3MutexEnd(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604975)

<a id="sym-604114"></a>

## sqlite3MemoryBarrier

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20890 · prototype

```
SQLITE_PRIVATE void sqlite3MemoryBarrier(void)
```

[Одноимённые определения макроса](macros.md#macro-2347)

Употребления имени в той же области · [строка 29207](symbols-0605.md#sym-604974) · [строка 43663](symbols-0606.md#sym-605396) · [строка 50930](symbols-0606.md#sym-605549) · [строка 181330](symbols-0608.md#sym-607892)

<a id="sym-604115"></a>

## sqlite3StatusValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20895 · prototype

```
SQLITE_PRIVATE sqlite3_int64 sqlite3StatusValue(int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604798)

<a id="sym-604116"></a>

## sqlite3StatusUp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20896 · prototype

```
SQLITE_PRIVATE void sqlite3StatusUp(int,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604799)

<a id="sym-604117"></a>

## sqlite3StatusDown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20897 · prototype

```
SQLITE_PRIVATE void sqlite3StatusDown(int,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604800)

<a id="sym-604118"></a>

## sqlite3StatusHighwater

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20898 · prototype

```
SQLITE_PRIVATE void sqlite3StatusHighwater(int,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604801)

<a id="sym-604119"></a>

## sqlite3LookasideUsed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20899 · prototype

```
SQLITE_PRIVATE int sqlite3LookasideUsed(sqlite3 *,int *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604805)

<a id="sym-604120"></a>

## sqlite3Pcache1Mutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20902 · prototype

```
SQLITE_PRIVATE sqlite3_mutex * sqlite3Pcache1Mutex(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605721)

Комментарий исходника

```
Access to mutexes used by sqlite3_status()
```

<a id="sym-604121"></a>

## sqlite3MallocMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20903 · prototype

```
SQLITE_PRIVATE sqlite3_mutex * sqlite3MallocMutex(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605029)

<a id="sym-604122"></a>

## sqlite3MutexWarnOnContention

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20906 · prototype

```
SQLITE_PRIVATE void sqlite3MutexWarnOnContention(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604973)

<a id="sym-604123"></a>

## sqlite3IsNaN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20916 · prototype

```
SQLITE_PRIVATE int sqlite3IsNaN(double)
```

[Разбор связанной реализации](symbols-0606.md#sym-605169)

<a id="sym-604124"></a>

## sqlite3IsOverflow

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20917 · prototype

```
SQLITE_PRIVATE int sqlite3IsOverflow(double)
```

[Разбор связанной реализации](symbols-0606.md#sym-605170)

<a id="sym-604125"></a>

## sqlite3FpDecode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20947 · prototype

```
SQLITE_PRIVATE void sqlite3FpDecode(FpDecode *,double,int,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605198)

<a id="sym-604126"></a>

## sqlite3MPrintf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20948 · prototype

```
SQLITE_PRIVATE char * sqlite3MPrintf(sqlite3 *,const char *,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605099)

<a id="sym-604127"></a>

## sqlite3VMPrintf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20949 · prototype

```
SQLITE_PRIVATE char * sqlite3VMPrintf(sqlite3 *,const char *,va_list)
```

[Разбор связанной реализации](symbols-0606.md#sym-605098)

<a id="sym-604128"></a>

## sqlite3DebugPrintf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20951 · prototype

```
SQLITE_PRIVATE void sqlite3DebugPrintf(const char *,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605106)

<a id="sym-604129"></a>

## sqlite3TestTextToPtr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20954 · prototype

```
SQLITE_PRIVATE void * sqlite3TestTextToPtr(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604130"></a>

## sqlite3TreeViewLine

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20958 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewLine(TreeView *,const char * zFormat,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605114)

<a id="sym-604131"></a>

## sqlite3TreeViewExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20959 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewExpr(TreeView *,const Expr *,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605123)

<a id="sym-604132"></a>

## sqlite3TreeViewBareExprList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20960 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewBareExprList(TreeView *,const ExprList *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605124)

<a id="sym-604133"></a>

## sqlite3TreeViewExprList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20961 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewExprList(TreeView *,const ExprList *,u8,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605125)

<a id="sym-604134"></a>

## sqlite3TreeViewBareIdList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20962 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewBareIdList(TreeView *,const IdList *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605126)

<a id="sym-604135"></a>

## sqlite3TreeViewIdList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20963 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewIdList(TreeView *,const IdList *,u8,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605127)

<a id="sym-604136"></a>

## sqlite3TreeViewColumnList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20964 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewColumnList(TreeView *,const Column *,int,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605116)

<a id="sym-604137"></a>

## sqlite3TreeViewSrcList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20965 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewSrcList(TreeView *,const SrcList *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605118)

<a id="sym-604138"></a>

## sqlite3TreeViewSelect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20966 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewSelect(TreeView *,const Select *,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605119)

<a id="sym-604139"></a>

## sqlite3TreeViewWith

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20967 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewWith(TreeView *,const With *,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605117)

<a id="sym-604140"></a>

## sqlite3TreeViewUpsert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20968 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewUpsert(TreeView *,const Upsert *,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605128)

<a id="sym-604141"></a>

## sqlite3TreeViewDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20970 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewDelete(const With *,const SrcList *,const Expr *,const ExprList *,const Expr *,const Trigger *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605129)

<a id="sym-604142"></a>

## sqlite3TreeViewInsert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20972 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewInsert(const With *,const SrcList *,const IdList *,const Select *,const ExprList *,int,const Upsert *,const Trigger *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605130)

<a id="sym-604143"></a>

## sqlite3TreeViewUpdate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20975 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewUpdate(const With *,const SrcList *,const ExprList *,const Expr *,int,const ExprList *,const Expr *,const Upsert *,const Trigger *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605131)

<a id="sym-604144"></a>

## sqlite3TreeViewTriggerStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20980 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewTriggerStep(TreeView *,const TriggerStep *,u8,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605132)

<a id="sym-604145"></a>

## sqlite3TreeViewTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20981 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewTrigger(TreeView *,const Trigger *,u8,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605133)

<a id="sym-604146"></a>

## sqlite3TreeViewWindow

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20984 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewWindow(TreeView *,const Window *,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605121)

<a id="sym-604147"></a>

## sqlite3TreeViewWinFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20985 · prototype

```
SQLITE_PRIVATE void sqlite3TreeViewWinFunc(TreeView *,const Window *,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605122)

<a id="sym-604148"></a>

## sqlite3ShowExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20987 · prototype

```
SQLITE_PRIVATE void sqlite3ShowExpr(const Expr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605134)

<a id="sym-604149"></a>

## sqlite3ShowExprList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20988 · prototype

```
SQLITE_PRIVATE void sqlite3ShowExprList(const ExprList *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605135)

<a id="sym-604150"></a>

## sqlite3ShowIdList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20989 · prototype

```
SQLITE_PRIVATE void sqlite3ShowIdList(const IdList *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605136)

<a id="sym-604151"></a>

## sqlite3ShowSrcList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20990 · prototype

```
SQLITE_PRIVATE void sqlite3ShowSrcList(const SrcList *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605137)

<a id="sym-604152"></a>

## sqlite3ShowSelect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20991 · prototype

```
SQLITE_PRIVATE void sqlite3ShowSelect(const Select *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605138)

<a id="sym-604153"></a>

## sqlite3ShowWith

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20992 · prototype

```
SQLITE_PRIVATE void sqlite3ShowWith(const With *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605139)

<a id="sym-604154"></a>

## sqlite3ShowUpsert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20993 · prototype

```
SQLITE_PRIVATE void sqlite3ShowUpsert(const Upsert *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605140)

<a id="sym-604155"></a>

## sqlite3ShowTriggerStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20995 · prototype

```
SQLITE_PRIVATE void sqlite3ShowTriggerStep(const TriggerStep *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605141)

<a id="sym-604156"></a>

## sqlite3ShowTriggerStepList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20996 · prototype

```
SQLITE_PRIVATE void sqlite3ShowTriggerStepList(const TriggerStep *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605142)

<a id="sym-604157"></a>

## sqlite3ShowTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20997 · prototype

```
SQLITE_PRIVATE void sqlite3ShowTrigger(const Trigger *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605143)

<a id="sym-604158"></a>

## sqlite3ShowTriggerList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 20998 · prototype

```
SQLITE_PRIVATE void sqlite3ShowTriggerList(const Trigger *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605144)

<a id="sym-604159"></a>

## sqlite3ShowWindow

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21001 · prototype

```
SQLITE_PRIVATE void sqlite3ShowWindow(const Window *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605145)

<a id="sym-604160"></a>

## sqlite3ShowWinFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21002 · prototype

```
SQLITE_PRIVATE void sqlite3ShowWinFunc(const Window *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605146)

<a id="sym-604161"></a>

## sqlite3SetString

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21006 · prototype

```
SQLITE_PRIVATE void sqlite3SetString(char **,sqlite3 *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605070)

<a id="sym-604162"></a>

## sqlite3ProgressCheck

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21007 · prototype

```
SQLITE_PRIVATE void sqlite3ProgressCheck(Parse *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605178)

<a id="sym-604163"></a>

## sqlite3ErrorMsg

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21008 · prototype

```
SQLITE_PRIVATE void sqlite3ErrorMsg(Parse *,const char *,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605179)

<a id="sym-604164"></a>

## sqlite3ErrorToParser

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21009 · prototype

```
SQLITE_PRIVATE int sqlite3ErrorToParser(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605180)

<a id="sym-604165"></a>

## sqlite3Dequote

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21010 · prototype

```
SQLITE_PRIVATE void sqlite3Dequote(char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605181)

<a id="sym-604166"></a>

## sqlite3DequoteExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21011 · prototype

```
SQLITE_PRIVATE void sqlite3DequoteExpr(Expr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605182)

<a id="sym-604167"></a>

## sqlite3DequoteToken

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21012 · prototype

```
SQLITE_PRIVATE void sqlite3DequoteToken(Token *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605184)

<a id="sym-604168"></a>

## sqlite3DequoteNumber

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21013 · prototype

```
SQLITE_PRIVATE void sqlite3DequoteNumber(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605183)

<a id="sym-604169"></a>

## sqlite3TokenInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21014 · prototype

```
SQLITE_PRIVATE void sqlite3TokenInit(Token *,char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605185)

<a id="sym-604170"></a>

## sqlite3KeywordCode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21015 · prototype

```
SQLITE_PRIVATE int sqlite3KeywordCode(const unsigned char *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607867)

<a id="sym-604171"></a>

## sqlite3RunParser

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21016 · prototype

```
SQLITE_PRIVATE int sqlite3RunParser(Parse *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607877)

<a id="sym-604172"></a>

## sqlite3FinishCoding

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21017 · prototype

```
SQLITE_PRIVATE void sqlite3FinishCoding(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607053)

<a id="sym-604173"></a>

## sqlite3GetTempReg

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21018 · prototype

```
SQLITE_PRIVATE int sqlite3GetTempReg(Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606949)

<a id="sym-604174"></a>

## sqlite3ReleaseTempReg

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21019 · prototype

```
SQLITE_PRIVATE void sqlite3ReleaseTempReg(Parse *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606950)

<a id="sym-604175"></a>

## sqlite3GetTempRange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21020 · prototype

```
SQLITE_PRIVATE int sqlite3GetTempRange(Parse *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606951)

<a id="sym-604176"></a>

## sqlite3ReleaseTempRange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21021 · prototype

```
SQLITE_PRIVATE void sqlite3ReleaseTempRange(Parse *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606952)

<a id="sym-604177"></a>

## sqlite3ClearTempRegCache

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21022 · prototype

```
SQLITE_PRIVATE void sqlite3ClearTempRegCache(Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606953)

<a id="sym-604178"></a>

## sqlite3TouchRegister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21023 · prototype

```
SQLITE_PRIVATE void sqlite3TouchRegister(Parse *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606954)

<a id="sym-604179"></a>

## sqlite3FirstAvailableRegister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21025 · prototype

```
SQLITE_PRIVATE int sqlite3FirstAvailableRegister(Parse *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606955)

<a id="sym-604180"></a>

## sqlite3NoTempsInRange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21028 · prototype

```
SQLITE_PRIVATE int sqlite3NoTempsInRange(Parse *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606956)

<a id="sym-604181"></a>

## sqlite3ExprAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21030 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprAlloc(sqlite3 *,int,const Token *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606821)

<a id="sym-604182"></a>

## sqlite3Expr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21031 · prototype

```
SQLITE_PRIVATE Expr * sqlite3Expr(sqlite3 *,int,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606822)

<a id="sym-604183"></a>

## sqlite3ExprAttachSubtrees

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21032 · prototype

```
SQLITE_PRIVATE void sqlite3ExprAttachSubtrees(sqlite3 *,Expr *,Expr *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606823)

<a id="sym-604184"></a>

## sqlite3PExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21033 · prototype

```
SQLITE_PRIVATE Expr * sqlite3PExpr(Parse *,int,Expr *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606824)

<a id="sym-604185"></a>

## sqlite3PExprAddSelect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21034 · prototype

```
SQLITE_PRIVATE void sqlite3PExprAddSelect(Parse *,Expr *,Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606825)

<a id="sym-604186"></a>

## sqlite3ExprAnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21035 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprAnd(Parse *,Expr *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606827)

<a id="sym-604187"></a>

## sqlite3ExprSimplifiedAndOr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21036 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprSimplifiedAndOr(Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606870)

<a id="sym-604188"></a>

## sqlite3ExprFunction

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21037 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprFunction(Parse *,ExprList *,const Token *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606828)

<a id="sym-604189"></a>

## sqlite3ExprAddFunctionOrderBy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21038 · prototype

```
SQLITE_PRIVATE void sqlite3ExprAddFunctionOrderBy(Parse *,Expr *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606830)

<a id="sym-604190"></a>

## sqlite3ExprOrderByAggregateError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21039 · prototype

```
SQLITE_PRIVATE void sqlite3ExprOrderByAggregateError(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606829)

<a id="sym-604191"></a>

## sqlite3ExprFunctionUsable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21040 · prototype

```
SQLITE_PRIVATE void sqlite3ExprFunctionUsable(Parse *,const Expr *,const FuncDef *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606831)

<a id="sym-604192"></a>

## sqlite3ExprAssignVarNumber

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21041 · prototype

```
SQLITE_PRIVATE void sqlite3ExprAssignVarNumber(Parse *,Expr *,u32)
```

[Разбор связанной реализации](symbols-0607.md#sym-606832)

<a id="sym-604193"></a>

## sqlite3ExprDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21042 · prototype

```
SQLITE_PRIVATE void sqlite3ExprDelete(sqlite3 *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606834)

<a id="sym-604194"></a>

## sqlite3ExprDeleteGeneric

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21043 · prototype

```
SQLITE_PRIVATE void sqlite3ExprDeleteGeneric(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606835)

<a id="sym-604195"></a>

## sqlite3ExprDeferredDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21044 · prototype

```
SQLITE_PRIVATE int sqlite3ExprDeferredDelete(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606837)

<a id="sym-604196"></a>

## sqlite3ExprUnmapAndDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21045 · prototype

```
SQLITE_PRIVATE void sqlite3ExprUnmapAndDelete(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606838)

<a id="sym-604197"></a>

## sqlite3ExprListAppend

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21046 · prototype

```
SQLITE_PRIVATE ExprList * sqlite3ExprListAppend(Parse *,ExprList *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606856)

<a id="sym-604198"></a>

## sqlite3ExprListAppendVector

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21047 · prototype

```
SQLITE_PRIVATE ExprList * sqlite3ExprListAppendVector(Parse *,ExprList *,IdList *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606857)

<a id="sym-604199"></a>

## sqlite3ExprListToValues

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21048 · prototype

```
SQLITE_PRIVATE Select * sqlite3ExprListToValues(Parse *,int,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606826)

<a id="sym-604200"></a>

## sqlite3ExprListSetSortOrder

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21049 · prototype

```
SQLITE_PRIVATE void sqlite3ExprListSetSortOrder(ExprList *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606858)

<a id="sym-604201"></a>

## sqlite3ExprListSetName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21050 · prototype

```
SQLITE_PRIVATE void sqlite3ExprListSetName(Parse *,ExprList *,const Token *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606859)

<a id="sym-604202"></a>

## sqlite3ExprListSetSpan

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21051 · prototype

```
SQLITE_PRIVATE void sqlite3ExprListSetSpan(Parse *,ExprList *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606860)

<a id="sym-604203"></a>

## sqlite3ExprListDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21052 · prototype

```
SQLITE_PRIVATE void sqlite3ExprListDelete(sqlite3 *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606863)

<a id="sym-604204"></a>

## sqlite3ExprListDeleteGeneric

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21053 · prototype

```
SQLITE_PRIVATE void sqlite3ExprListDeleteGeneric(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606864)

<a id="sym-604205"></a>

## sqlite3ExprListFlags

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21054 · prototype

```
SQLITE_PRIVATE u32 sqlite3ExprListFlags(const ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606865)

<a id="sym-604206"></a>

## sqlite3IndexHasDuplicateRootPage

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21055 · prototype

```
SQLITE_PRIVATE int sqlite3IndexHasDuplicateRootPage(Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607373)

<a id="sym-604207"></a>

## sqlite3Init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21056 · prototype

```
SQLITE_PRIVATE int sqlite3Init(sqlite3 *,char **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607377)

<a id="sym-604208"></a>

## sqlite3InitCallback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21057 · prototype

```
SQLITE_PRIVATE int sqlite3InitCallback(void *,int,char **,char **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607375)

<a id="sym-604209"></a>

## sqlite3InitOne

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21058 · prototype

```
SQLITE_PRIVATE int sqlite3InitOne(sqlite3 *,int,char **,u32)
```

[Разбор связанной реализации](symbols-0608.md#sym-607376)

<a id="sym-604210"></a>

## sqlite3Pragma

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21059 · prototype

```
SQLITE_PRIVATE void sqlite3Pragma(Parse *,Token *,Token *,Token *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607359)

<a id="sym-604211"></a>

## sqlite3PragmaVtabRegister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21061 · prototype

```
SQLITE_PRIVATE Module * sqlite3PragmaVtabRegister(sqlite3 *,const char * zName)
```

[Разбор связанной реализации](symbols-0608.md#sym-607371)

<a id="sym-604212"></a>

## sqlite3ResetAllSchemasOfConnection

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21063 · prototype

```
SQLITE_PRIVATE void sqlite3ResetAllSchemasOfConnection(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607065)

<a id="sym-604213"></a>

## sqlite3ResetOneSchema

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21064 · prototype

```
SQLITE_PRIVATE void sqlite3ResetOneSchema(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607064)

<a id="sym-604214"></a>

## sqlite3CollapseDatabaseArray

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21065 · prototype

```
SQLITE_PRIVATE void sqlite3CollapseDatabaseArray(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607063)

<a id="sym-604215"></a>

## sqlite3CommitInternalChanges

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21066 · prototype

```
SQLITE_PRIVATE void sqlite3CommitInternalChanges(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607066)

<a id="sym-604216"></a>

## sqlite3ColumnSetExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21067 · prototype

```
SQLITE_PRIVATE void sqlite3ColumnSetExpr(Parse *,Table *,Column *,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607067)

<a id="sym-604217"></a>

## sqlite3ColumnExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21068 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ColumnExpr(Table *,Column *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607068)

<a id="sym-604218"></a>

## sqlite3ColumnSetColl

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21069 · prototype

```
SQLITE_PRIVATE void sqlite3ColumnSetColl(sqlite3 *,Column *,const char * zColl)
```

[Разбор связанной реализации](symbols-0608.md#sym-607069)

<a id="sym-604219"></a>

## sqlite3ColumnColl

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21070 · prototype

```
SQLITE_PRIVATE const char * sqlite3ColumnColl(Column *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607070)

<a id="sym-604220"></a>

## sqlite3DeleteColumnNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21071 · prototype

```
SQLITE_PRIVATE void sqlite3DeleteColumnNames(sqlite3 *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607071)

<a id="sym-604221"></a>

## sqlite3GenerateColumnNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21072 · prototype

```
SQLITE_PRIVATE void sqlite3GenerateColumnNames(Parse * pParse,Select * pSelect)
```

[Разбор связанной реализации](symbols-0608.md#sym-607425)

<a id="sym-604222"></a>

## sqlite3ColumnsFromExprList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21073 · prototype

```
SQLITE_PRIVATE int sqlite3ColumnsFromExprList(Parse *,ExprList *,i16 *,Column **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607426)

<a id="sym-604223"></a>

## sqlite3SubqueryColumnTypes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21074 · prototype

```
SQLITE_PRIVATE void sqlite3SubqueryColumnTypes(Parse *,Table *,Select *,char)
```

[Разбор связанной реализации](symbols-0608.md#sym-607427)

<a id="sym-604224"></a>

## sqlite3ResultSetOfSelect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21075 · prototype

```
SQLITE_PRIVATE Table * sqlite3ResultSetOfSelect(Parse *,Select *,char)
```

[Разбор связанной реализации](symbols-0608.md#sym-607428)

<a id="sym-604225"></a>

## sqlite3OpenSchemaTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21076 · prototype

```
SQLITE_PRIVATE void sqlite3OpenSchemaTable(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607077)

<a id="sym-604226"></a>

## sqlite3PrimaryKeyIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21077 · prototype

```
SQLITE_PRIVATE Index * sqlite3PrimaryKeyIndex(Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607083)

<a id="sym-604227"></a>

## sqlite3TableColumnToIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21078 · prototype

```
SQLITE_PRIVATE i16 sqlite3TableColumnToIndex(Index *,i16)
```

[Разбор связанной реализации](symbols-0608.md#sym-607084)

<a id="sym-604228"></a>

## sqlite3TableColumnToStorage

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21083 · prototype

```
SQLITE_PRIVATE i16 sqlite3TableColumnToStorage(Table *,i16)
```

[Разбор связанной реализации](symbols-0608.md#sym-607086)

<a id="sym-604229"></a>

## sqlite3StorageColumnToTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21084 · prototype

```
SQLITE_PRIVATE i16 sqlite3StorageColumnToTable(Table *,i16)
```

[Разбор связанной реализации](symbols-0608.md#sym-607085)

<a id="sym-604230"></a>

## sqlite3StartTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21086 · prototype

```
SQLITE_PRIVATE void sqlite3StartTable(Parse *,Token *,Token *,int,int,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607088)

<a id="sym-604231"></a>

## sqlite3ColumnPropertiesFromName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21088 · prototype

```
SQLITE_PRIVATE void sqlite3ColumnPropertiesFromName(Table *,Column *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607089)

<a id="sym-604232"></a>

## sqlite3AddColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21092 · prototype

```
SQLITE_PRIVATE void sqlite3AddColumn(Parse *,Token,Token)
```

[Разбор связанной реализации](symbols-0608.md#sym-607092)

<a id="sym-604233"></a>

## sqlite3AddNotNull

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21093 · prototype

```
SQLITE_PRIVATE void sqlite3AddNotNull(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607093)

<a id="sym-604234"></a>

## sqlite3AddPrimaryKey

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21094 · prototype

```
SQLITE_PRIVATE void sqlite3AddPrimaryKey(Parse *,ExprList *,int,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607098)

<a id="sym-604235"></a>

## sqlite3AddCheckConstraint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21095 · prototype

```
SQLITE_PRIVATE void sqlite3AddCheckConstraint(Parse *,Expr *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607099)

<a id="sym-604236"></a>

## sqlite3AddDefaultValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21096 · prototype

```
SQLITE_PRIVATE void sqlite3AddDefaultValue(Parse *,Expr *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607095)

<a id="sym-604237"></a>

## sqlite3AddCollateType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21097 · prototype

```
SQLITE_PRIVATE void sqlite3AddCollateType(Parse *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607100)

<a id="sym-604238"></a>

## sqlite3AddGenerated

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21098 · prototype

```
SQLITE_PRIVATE void sqlite3AddGenerated(Parse *,Expr *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607101)

<a id="sym-604239"></a>

## sqlite3EndTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21099 · prototype

```
SQLITE_PRIVATE void sqlite3EndTable(Parse *,Token *,Token *,u32,Select *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607118)

<a id="sym-604240"></a>

## sqlite3AddReturning

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21100 · prototype

```
SQLITE_PRIVATE void sqlite3AddReturning(Parse *,ExprList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607091)

<a id="sym-604241"></a>

## sqlite3ParseUri

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21101 · prototype

```
SQLITE_PRIVATE int sqlite3ParseUri(const char *,const char *,unsigned int *,sqlite3_vfs **,char **,char **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607961)

<a id="sym-604242"></a>

## sqlite3DbNameToBtree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21104 · prototype

```
SQLITE_PRIVATE Btree * sqlite3DbNameToBtree(sqlite3 *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-608000)

<a id="sym-604243"></a>

## sqlite3FaultSim

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21109 · prototype

```
SQLITE_PRIVATE int sqlite3FaultSim(int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605168)

<a id="sym-604244"></a>

## sqlite3BitvecCreate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21112 · prototype

```
SQLITE_PRIVATE Bitvec * sqlite3BitvecCreate(u32)
```

[Разбор связанной реализации](symbols-0606.md#sym-605638)

<a id="sym-604245"></a>

## sqlite3BitvecTest

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21113 · prototype

```
SQLITE_PRIVATE int sqlite3BitvecTest(Bitvec *,u32)
```

[Разбор связанной реализации](symbols-0606.md#sym-605640)

<a id="sym-604246"></a>

## sqlite3BitvecTestNotNull

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21114 · prototype

```
SQLITE_PRIVATE int sqlite3BitvecTestNotNull(Bitvec *,u32)
```

[Разбор связанной реализации](symbols-0606.md#sym-605639)

<a id="sym-604247"></a>

## sqlite3BitvecSet

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21115 · prototype

```
SQLITE_PRIVATE int sqlite3BitvecSet(Bitvec *,u32)
```

[Разбор связанной реализации](symbols-0606.md#sym-605641)

<a id="sym-604248"></a>

## sqlite3BitvecClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21116 · prototype

```
SQLITE_PRIVATE void sqlite3BitvecClear(Bitvec *,u32,void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605642)

<a id="sym-604249"></a>

## sqlite3BitvecDestroy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21117 · prototype

```
SQLITE_PRIVATE void sqlite3BitvecDestroy(Bitvec *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605643)

<a id="sym-604250"></a>

## sqlite3BitvecSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21118 · prototype

```
SQLITE_PRIVATE u32 sqlite3BitvecSize(Bitvec *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605644)

<a id="sym-604251"></a>

## sqlite3BitvecBuiltinTest

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21120 · prototype

```
SQLITE_PRIVATE int sqlite3BitvecBuiltinTest(int,int *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605645)

<a id="sym-604252"></a>

## sqlite3RowSetInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21123 · prototype

```
SQLITE_PRIVATE RowSet * sqlite3RowSetInit(sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605724)

<a id="sym-604253"></a>

## sqlite3RowSetDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21124 · prototype

```
SQLITE_PRIVATE void sqlite3RowSetDelete(void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605726)

<a id="sym-604254"></a>

## sqlite3RowSetClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21125 · prototype

```
SQLITE_PRIVATE void sqlite3RowSetClear(void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605725)

<a id="sym-604255"></a>

## sqlite3RowSetInsert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21126 · prototype

```
SQLITE_PRIVATE void sqlite3RowSetInsert(RowSet *,i64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605728)

<a id="sym-604256"></a>

## sqlite3RowSetTest

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21127 · prototype

```
SQLITE_PRIVATE int sqlite3RowSetTest(RowSet *,int iBatch,i64)
```

Реализация для этой записи пока не установлена.

<a id="sym-604257"></a>

## sqlite3RowSetNext

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21128 · prototype

```
SQLITE_PRIVATE int sqlite3RowSetNext(RowSet *,i64 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605734)

<a id="sym-604258"></a>

## sqlite3CreateView

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21130 · prototype

```
SQLITE_PRIVATE void sqlite3CreateView(Parse *,Token *,Token *,Token *,ExprList *,Select *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607119)

<a id="sym-604259"></a>

## sqlite3ViewGetColumnNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21133 · prototype

```
SQLITE_PRIVATE int sqlite3ViewGetColumnNames(Parse *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607121)

<a id="sym-604260"></a>

## sqlite3DbMaskAllZero

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21139 · prototype

```
SQLITE_PRIVATE int sqlite3DbMaskAllZero(yDbMask)
```

[Разбор связанной реализации](symbols-0608.md#sym-607052)

<a id="sym-604261"></a>

## sqlite3DropTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21141 · prototype

```
SQLITE_PRIVATE void sqlite3DropTable(Parse *,SrcList *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607130)

<a id="sym-604262"></a>

## sqlite3CodeDropTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21142 · prototype

```
SQLITE_PRIVATE void sqlite3CodeDropTable(Parse *,Table *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607127)

<a id="sym-604263"></a>

## sqlite3DeleteTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21143 · prototype

```
SQLITE_PRIVATE void sqlite3DeleteTable(sqlite3 *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607073)

<a id="sym-604264"></a>

## sqlite3DeleteTableGeneric

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21144 · prototype

```
SQLITE_PRIVATE void sqlite3DeleteTableGeneric(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607074)

<a id="sym-604265"></a>

## sqlite3FreeIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21145 · prototype

```
SQLITE_PRIVATE void sqlite3FreeIndex(sqlite3 *,Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607061)

<a id="sym-604266"></a>

## sqlite3AutoincrementBegin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21147 · prototype

```
SQLITE_PRIVATE void sqlite3AutoincrementBegin(Parse * pParse)
```

[Разбор связанной реализации](symbols-0608.md#sym-607313)

<a id="sym-604267"></a>

## sqlite3AutoincrementEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21148 · prototype

```
SQLITE_PRIVATE void sqlite3AutoincrementEnd(Parse * pParse)
```

[Разбор связанной реализации](symbols-0608.md#sym-607316)

<a id="sym-604268"></a>

## sqlite3Insert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21153 · prototype

```
SQLITE_PRIVATE void sqlite3Insert(Parse *,SrcList *,Select *,IdList *,int,Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607322)

<a id="sym-604269"></a>

## sqlite3ComputeGeneratedColumns

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21155 · prototype

```
SQLITE_PRIVATE void sqlite3ComputeGeneratedColumns(Parse *,int,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607311)

<a id="sym-604270"></a>

## sqlite3ArrayAllocate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21157 · prototype

```
SQLITE_PRIVATE void * sqlite3ArrayAllocate(sqlite3 *,void *,int,int *,int *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607139)

<a id="sym-604271"></a>

## sqlite3IdListAppend

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21158 · prototype

```
SQLITE_PRIVATE IdList * sqlite3IdListAppend(Parse *,IdList *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607140)

<a id="sym-604272"></a>

## sqlite3IdListIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21159 · prototype

```
SQLITE_PRIVATE int sqlite3IdListIndex(IdList *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607142)

<a id="sym-604273"></a>

## sqlite3SrcListEnlarge

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21160 · prototype

```
SQLITE_PRIVATE SrcList * sqlite3SrcListEnlarge(Parse *,SrcList *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607143)

<a id="sym-604274"></a>

## sqlite3SrcListAppendList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21161 · prototype

```
SQLITE_PRIVATE SrcList * sqlite3SrcListAppendList(Parse * pParse,SrcList * p1,SrcList * p2)
```

[Разбор связанной реализации](symbols-0608.md#sym-607152)

<a id="sym-604275"></a>

## sqlite3SrcListAppend

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21162 · prototype

```
SQLITE_PRIVATE SrcList * sqlite3SrcListAppend(Parse *,SrcList *,Token *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607144)

<a id="sym-604276"></a>

## sqlite3SubqueryDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21163 · prototype

```
SQLITE_PRIVATE void sqlite3SubqueryDelete(sqlite3 *,Subquery *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607146)

<a id="sym-604277"></a>

## sqlite3SubqueryDetach

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21164 · prototype

```
SQLITE_PRIVATE Select * sqlite3SubqueryDetach(sqlite3 *,SrcItem *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607147)

<a id="sym-604278"></a>

## sqlite3SrcItemAttachSubquery

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21165 · prototype

```
SQLITE_PRIVATE int sqlite3SrcItemAttachSubquery(Parse *,SrcItem *,Select *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607149)

<a id="sym-604279"></a>

## sqlite3SrcListAppendFromTerm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21166 · prototype

```
SQLITE_PRIVATE SrcList * sqlite3SrcListAppendFromTerm(Parse *,SrcList *,Token *,Token *,Token *,Select *,OnOrUsing *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607150)

<a id="sym-604280"></a>

## sqlite3SrcListIndexedBy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21168 · prototype

```
SQLITE_PRIVATE void sqlite3SrcListIndexedBy(Parse *,SrcList *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607151)

<a id="sym-604281"></a>

## sqlite3SrcListFuncArgs

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21169 · prototype

```
SQLITE_PRIVATE void sqlite3SrcListFuncArgs(Parse *,SrcList *,ExprList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607153)

<a id="sym-604282"></a>

## sqlite3IndexedByLookup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21170 · prototype

```
SQLITE_PRIVATE int sqlite3IndexedByLookup(Parse *,SrcItem *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607465)

<a id="sym-604283"></a>

## sqlite3SrcListShiftJoinType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21171 · prototype

```
SQLITE_PRIVATE void sqlite3SrcListShiftJoinType(Parse *,SrcList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607154)

<a id="sym-604284"></a>

## sqlite3SrcListAssignCursors

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21172 · prototype

```
SQLITE_PRIVATE void sqlite3SrcListAssignCursors(Parse *,SrcList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607145)

<a id="sym-604285"></a>

## sqlite3IdListDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21173 · prototype

```
SQLITE_PRIVATE void sqlite3IdListDelete(sqlite3 *,IdList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607141)

<a id="sym-604286"></a>

## sqlite3ClearOnOrUsing

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21174 · prototype

```
SQLITE_PRIVATE void sqlite3ClearOnOrUsing(sqlite3 *,OnOrUsing *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606836)

<a id="sym-604287"></a>

## sqlite3SrcListDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21175 · prototype

```
SQLITE_PRIVATE void sqlite3SrcListDelete(sqlite3 *,SrcList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607148)

<a id="sym-604288"></a>

## sqlite3AllocateIndexObject

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21176 · prototype

```
SQLITE_PRIVATE Index * sqlite3AllocateIndexObject(sqlite3 *,i16,int,char **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607134)

<a id="sym-604289"></a>

## sqlite3CreateIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21177 · prototype

```
SQLITE_PRIVATE void sqlite3CreateIndex(Parse *,Token *,Token *,SrcList *,ExprList *,int,Token *,Expr *,int,int,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607136)

<a id="sym-604290"></a>

## sqlite3DropIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21179 · prototype

```
SQLITE_PRIVATE void sqlite3DropIndex(Parse *,SrcList *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607138)

<a id="sym-604291"></a>

## sqlite3Select

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21180 · prototype

```
SQLITE_PRIVATE int sqlite3Select(Parse *,Select *,SelectDest *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607497)

<a id="sym-604292"></a>

## sqlite3SelectNew

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21181 · prototype

```
SQLITE_PRIVATE Select * sqlite3SelectNew(Parse *,ExprList *,SrcList *,Expr *,ExprList *,Expr *,ExprList *,u32,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607396)

<a id="sym-604293"></a>

## sqlite3SelectDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21183 · prototype

```
SQLITE_PRIVATE void sqlite3SelectDelete(sqlite3 *,Select *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607397)

<a id="sym-604294"></a>

## sqlite3SelectDeleteGeneric

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21184 · prototype

```
SQLITE_PRIVATE void sqlite3SelectDeleteGeneric(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607398)

<a id="sym-604295"></a>

## sqlite3SrcListLookup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21185 · prototype

```
SQLITE_PRIVATE Table * sqlite3SrcListLookup(Parse *,SrcList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607193)

<a id="sym-604296"></a>

## sqlite3IsReadOnly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21186 · prototype

```
SQLITE_PRIVATE int sqlite3IsReadOnly(Parse *,Table *,Trigger *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607197)

<a id="sym-604297"></a>

## sqlite3OpenTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21187 · prototype

```
SQLITE_PRIVATE void sqlite3OpenTable(Parse *,int iCur,int iDb,Table *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607304)

<a id="sym-604298"></a>

## sqlite3LimitWhere

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21189 · prototype

```
SQLITE_PRIVATE Expr * sqlite3LimitWhere(Parse *,SrcList *,Expr *,ExprList *,Expr *,char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607199)

<a id="sym-604299"></a>

## sqlite3CodeChangeCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21191 · prototype

```
SQLITE_PRIVATE void sqlite3CodeChangeCount(Vdbe *,int,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607194)

<a id="sym-604300"></a>

## sqlite3DeleteFrom

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21192 · prototype

```
SQLITE_PRIVATE void sqlite3DeleteFrom(Parse *,SrcList *,Expr *,ExprList *,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607200)

<a id="sym-604301"></a>

## sqlite3Update

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21193 · prototype

```
SQLITE_PRIVATE void sqlite3Update(Parse *,SrcList *,ExprList *,Expr *,int,ExprList *,Expr *,Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607541)

<a id="sym-604302"></a>

## sqlite3WhereBegin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21195 · prototype

```
SQLITE_PRIVATE WhereInfo * sqlite3WhereBegin(Parse *,SrcList *,Expr *,ExprList *,ExprList *,Select *,u16,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607771)

<a id="sym-604303"></a>

## sqlite3WhereEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21197 · prototype

```
SQLITE_PRIVATE void sqlite3WhereEnd(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607773)

<a id="sym-604304"></a>

## sqlite3WhereOutputRowCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21198 · prototype

```
SQLITE_PRIVATE LogEst sqlite3WhereOutputRowCount(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607671)

<a id="sym-604305"></a>

## sqlite3WhereIsDistinct

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21199 · prototype

```
SQLITE_PRIVATE int sqlite3WhereIsDistinct(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607672)

<a id="sym-604306"></a>

## sqlite3WhereIsOrdered

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21200 · prototype

```
SQLITE_PRIVATE int sqlite3WhereIsOrdered(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607673)

<a id="sym-604307"></a>

## sqlite3WhereOrderByLimitOptLabel

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21201 · prototype

```
SQLITE_PRIVATE int sqlite3WhereOrderByLimitOptLabel(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607674)

<a id="sym-604308"></a>

## sqlite3WhereMinMaxOptEarlyOut

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21202 · prototype

```
SQLITE_PRIVATE void sqlite3WhereMinMaxOptEarlyOut(Vdbe *,WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607675)

<a id="sym-604309"></a>

## sqlite3WhereIsSorted

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21203 · prototype

```
SQLITE_PRIVATE int sqlite3WhereIsSorted(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607757)

<a id="sym-604310"></a>

## sqlite3WhereContinueLabel

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21204 · prototype

```
SQLITE_PRIVATE int sqlite3WhereContinueLabel(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607676)

<a id="sym-604311"></a>

## sqlite3WhereBreakLabel

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21205 · prototype

```
SQLITE_PRIVATE int sqlite3WhereBreakLabel(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607677)

<a id="sym-604312"></a>

## sqlite3WhereOkOnePass

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21206 · prototype

```
SQLITE_PRIVATE int sqlite3WhereOkOnePass(WhereInfo *,int *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607678)

<a id="sym-604313"></a>

## sqlite3WhereUsesDeferredSeek

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21210 · prototype

```
SQLITE_PRIVATE int sqlite3WhereUsesDeferredSeek(WhereInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607679)

<a id="sym-604314"></a>

## sqlite3ExprCodeLoadIndexColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21211 · prototype

```
SQLITE_PRIVATE void sqlite3ExprCodeLoadIndexColumn(Parse *,Index *,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606902)

<a id="sym-604315"></a>

## sqlite3ExprCodeGetColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21212 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCodeGetColumn(Parse *,Table *,int,int,int,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606905)

<a id="sym-604316"></a>

## sqlite3ExprCodeGetColumnOfTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21213 · prototype

```
SQLITE_PRIVATE void sqlite3ExprCodeGetColumnOfTable(Vdbe *,Table *,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606904)

<a id="sym-604317"></a>

## sqlite3ExprCodeMove

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21214 · prototype

```
SQLITE_PRIVATE void sqlite3ExprCodeMove(Parse *,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606906)

<a id="sym-604318"></a>

## sqlite3ExprToRegister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21215 · prototype

```
SQLITE_PRIVATE void sqlite3ExprToRegister(Expr * pExpr,int iReg)
```

[Разбор связанной реализации](symbols-0607.md#sym-606907)

<a id="sym-604319"></a>

## sqlite3ExprCode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21216 · prototype

```
SQLITE_PRIVATE void sqlite3ExprCode(Parse *,Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606918)

<a id="sym-604320"></a>

## sqlite3ExprCodeGeneratedColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21218 · prototype

```
SQLITE_PRIVATE void sqlite3ExprCodeGeneratedColumn(Parse *,Table *,Column *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606903)

<a id="sym-604321"></a>

## sqlite3ExprCodeCopy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21220 · prototype

```
SQLITE_PRIVATE void sqlite3ExprCodeCopy(Parse *,Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606919)

<a id="sym-604322"></a>

## sqlite3ExprCodeFactorable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21221 · prototype

```
SQLITE_PRIVATE void sqlite3ExprCodeFactorable(Parse *,Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606920)

<a id="sym-604323"></a>

## sqlite3ExprCodeRunJustOnce

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21222 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCodeRunJustOnce(Parse *,Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606916)

<a id="sym-604324"></a>

## sqlite3ExprCodeTemp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21223 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCodeTemp(Parse *,Expr *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606917)

<a id="sym-604325"></a>

## sqlite3ExprCodeTarget

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21224 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCodeTarget(Parse *,Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606915)

<a id="sym-604326"></a>

## sqlite3ExprCodeExprList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21225 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCodeExprList(Parse *,ExprList *,int,int,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606921)

<a id="sym-604327"></a>

## sqlite3ExprIfTrue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21230 · prototype

```
SQLITE_PRIVATE void sqlite3ExprIfTrue(Parse *,Expr *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606923)

<a id="sym-604328"></a>

## sqlite3ExprIfFalse

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21231 · prototype

```
SQLITE_PRIVATE void sqlite3ExprIfFalse(Parse *,Expr *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606924)

<a id="sym-604329"></a>

## sqlite3ExprIfFalseDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21232 · prototype

```
SQLITE_PRIVATE void sqlite3ExprIfFalseDup(Parse *,Expr *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606925)

<a id="sym-604330"></a>

## sqlite3FindTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21233 · prototype

```
SQLITE_PRIVATE Table * sqlite3FindTable(sqlite3 *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607056)

<a id="sym-604331"></a>

## sqlite3LocateTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21236 · prototype

```
SQLITE_PRIVATE Table * sqlite3LocateTable(Parse *,u32 flags,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607057)

<a id="sym-604332"></a>

## sqlite3PreferredTableName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21237 · prototype

```
SQLITE_PRIVATE const char * sqlite3PreferredTableName(const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607059)

<a id="sym-604333"></a>

## sqlite3LocateTableItem

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21238 · prototype

```
SQLITE_PRIVATE Table * sqlite3LocateTableItem(Parse *,u32 flags,SrcItem *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607058)

<a id="sym-604334"></a>

## sqlite3FindIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21239 · prototype

```
SQLITE_PRIVATE Index * sqlite3FindIndex(sqlite3 *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607060)

<a id="sym-604335"></a>

## sqlite3UnlinkAndDeleteTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21240 · prototype

```
SQLITE_PRIVATE void sqlite3UnlinkAndDeleteTable(sqlite3 *,int,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607075)

<a id="sym-604336"></a>

## sqlite3UnlinkAndDeleteIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21241 · prototype

```
SQLITE_PRIVATE void sqlite3UnlinkAndDeleteIndex(sqlite3 *,int,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607062)

<a id="sym-604337"></a>

## sqlite3Vacuum

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21242 · prototype

```
SQLITE_PRIVATE void sqlite3Vacuum(Parse *,Token *,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607553)

<a id="sym-604338"></a>

## sqlite3RunVacuum

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21243 · prototype

```
SQLITE_PRIVATE int sqlite3RunVacuum(char **,sqlite3 *,int,sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604339"></a>

## sqlite3NameFromToken

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21244 · prototype

```
SQLITE_PRIVATE char * sqlite3NameFromToken(sqlite3 *,const Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607076)

<a id="sym-604340"></a>

## sqlite3ExprCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21245 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCompare(const Parse *,const Expr *,const Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606927)

<a id="sym-604341"></a>

## sqlite3ExprCompareSkip

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21246 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCompareSkip(Expr *,Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606929)

<a id="sym-604342"></a>

## sqlite3ExprListCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21247 · prototype

```
SQLITE_PRIVATE int sqlite3ExprListCompare(const ExprList *,const ExprList *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606928)

<a id="sym-604343"></a>

## sqlite3ExprImpliesExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21248 · prototype

```
SQLITE_PRIVATE int sqlite3ExprImpliesExpr(const Parse *,const Expr *,const Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606931)

<a id="sym-604344"></a>

## sqlite3ExprImpliesNonNullRow

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21249 · prototype

```
SQLITE_PRIVATE int sqlite3ExprImpliesNonNullRow(Expr *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606934)

<a id="sym-604345"></a>

## sqlite3AggInfoPersistWalkerInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21250 · prototype

```
SQLITE_PRIVATE void sqlite3AggInfoPersistWalkerInit(Walker *,Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606942)

<a id="sym-604346"></a>

## sqlite3ExprAnalyzeAggregates

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21251 · prototype

```
SQLITE_PRIVATE void sqlite3ExprAnalyzeAggregates(NameContext *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606947)

<a id="sym-604347"></a>

## sqlite3ExprAnalyzeAggList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21252 · prototype

```
SQLITE_PRIVATE void sqlite3ExprAnalyzeAggList(NameContext *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606948)

<a id="sym-604348"></a>

## sqlite3ExprCoveredByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21253 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCoveredByIndex(Expr *,int iCur,Index * pIdx)
```

[Разбор связанной реализации](symbols-0607.md#sym-606936)

<a id="sym-604349"></a>

## sqlite3ReferencesSrcList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21254 · prototype

```
SQLITE_PRIVATE int sqlite3ReferencesSrcList(Parse *,Expr *,SrcList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606940)

<a id="sym-604350"></a>

## sqlite3GetVdbe

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21255 · prototype

```
SQLITE_PRIVATE Vdbe * sqlite3GetVdbe(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607429)

<a id="sym-604351"></a>

## sqlite3PrngSaveState

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21257 · prototype

```
SQLITE_PRIVATE void sqlite3PrngSaveState(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605149)

<a id="sym-604352"></a>

## sqlite3PrngRestoreState

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21258 · prototype

```
SQLITE_PRIVATE void sqlite3PrngRestoreState(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605150)

<a id="sym-604353"></a>

## sqlite3RollbackAll

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21260 · prototype

```
SQLITE_PRIVATE void sqlite3RollbackAll(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607919)

<a id="sym-604354"></a>

## sqlite3CodeVerifySchema

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21261 · prototype

```
SQLITE_PRIVATE void sqlite3CodeVerifySchema(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607160)

<a id="sym-604355"></a>

## sqlite3CodeVerifyNamedSchema

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21262 · prototype

```
SQLITE_PRIVATE void sqlite3CodeVerifyNamedSchema(Parse *,const char * zDb)
```

[Разбор связанной реализации](symbols-0608.md#sym-607161)

<a id="sym-604356"></a>

## sqlite3BeginTransaction

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21263 · prototype

```
SQLITE_PRIVATE void sqlite3BeginTransaction(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607155)

<a id="sym-604357"></a>

## sqlite3EndTransaction

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21264 · prototype

```
SQLITE_PRIVATE void sqlite3EndTransaction(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607156)

<a id="sym-604358"></a>

## sqlite3Savepoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21265 · prototype

```
SQLITE_PRIVATE void sqlite3Savepoint(Parse *,int,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607157)

<a id="sym-604359"></a>

## sqlite3CloseSavepoints

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21266 · prototype

```
SQLITE_PRIVATE void sqlite3CloseSavepoints(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607910)

<a id="sym-604360"></a>

## sqlite3LeaveMutexAndCloseZombie

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21267 · prototype

```
SQLITE_PRIVATE void sqlite3LeaveMutexAndCloseZombie(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607918)

<a id="sym-604361"></a>

## sqlite3IsTrueOrFalse

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21268 · prototype

```
SQLITE_PRIVATE u32 sqlite3IsTrueOrFalse(const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606867)

<a id="sym-604362"></a>

## sqlite3ExprIdToTrueFalse

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21269 · prototype

```
SQLITE_PRIVATE int sqlite3ExprIdToTrueFalse(Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606868)

<a id="sym-604363"></a>

## sqlite3ExprTruthValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21270 · prototype

```
SQLITE_PRIVATE int sqlite3ExprTruthValue(const Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606869)

<a id="sym-604364"></a>

## sqlite3ExprIsConstant

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21271 · prototype

```
SQLITE_PRIVATE int sqlite3ExprIsConstant(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606874)

<a id="sym-604365"></a>

## sqlite3ExprIsConstantOrFunction

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21272 · prototype

```
SQLITE_PRIVATE int sqlite3ExprIsConstantOrFunction(Expr *,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606881)

<a id="sym-604366"></a>

## sqlite3ExprIsConstantOrGroupBy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21273 · prototype

```
SQLITE_PRIVATE int sqlite3ExprIsConstantOrGroupBy(Parse *,Expr *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606880)

<a id="sym-604367"></a>

## sqlite3ExprIsSingleTableConstraint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21274 · prototype

```
SQLITE_PRIVATE int sqlite3ExprIsSingleTableConstraint(Expr *,const SrcList *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606878)

<a id="sym-604368"></a>

## sqlite3ExprContainsSubquery

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21276 · prototype

```
SQLITE_PRIVATE int sqlite3ExprContainsSubquery(Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606882)

<a id="sym-604369"></a>

## sqlite3ExprIsInteger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21278 · prototype

```
SQLITE_PRIVATE int sqlite3ExprIsInteger(const Expr *,int *,Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606883)

<a id="sym-604370"></a>

## sqlite3ExprCanBeNull

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21279 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCanBeNull(const Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606884)

<a id="sym-604371"></a>

## sqlite3ExprNeedsNoAffinityChange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21280 · prototype

```
SQLITE_PRIVATE int sqlite3ExprNeedsNoAffinityChange(const Expr *,char)
```

[Разбор связанной реализации](symbols-0607.md#sym-606885)

<a id="sym-604372"></a>

## sqlite3IsRowid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21281 · prototype

```
SQLITE_PRIVATE int sqlite3IsRowid(const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606886)

<a id="sym-604373"></a>

## sqlite3RowidAlias

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21282 · prototype

```
SQLITE_PRIVATE const char * sqlite3RowidAlias(Table * pTab)
```

[Разбор связанной реализации](symbols-0607.md#sym-606887)

<a id="sym-604374"></a>

## sqlite3GenerateRowDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21283 · prototype

```
SQLITE_PRIVATE void sqlite3GenerateRowDelete(Parse *,Table *,Trigger *,int,int,int,i16,u8,u8,u8,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607201)

<a id="sym-604375"></a>

## sqlite3GenerateRowIndexDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21285 · prototype

```
SQLITE_PRIVATE void sqlite3GenerateRowIndexDelete(Parse *,Table *,int,int,int *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607202)

<a id="sym-604376"></a>

## sqlite3GenerateIndexKey

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21286 · prototype

```
SQLITE_PRIVATE int sqlite3GenerateIndexKey(Parse *,Index *,int,int,int,int *,Index *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607203)

<a id="sym-604377"></a>

## sqlite3ResolvePartIdxLabel

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21287 · prototype

```
SQLITE_PRIVATE void sqlite3ResolvePartIdxLabel(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607204)

<a id="sym-604378"></a>

## sqlite3ExprReferencesUpdatedColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21288 · prototype

```
SQLITE_PRIVATE int sqlite3ExprReferencesUpdatedColumn(Expr *,int *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607324)

<a id="sym-604379"></a>

## sqlite3GenerateConstraintChecks

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21289 · prototype

```
SQLITE_PRIVATE void sqlite3GenerateConstraintChecks(Parse *,Table *,int *,int,int,int,int,u8,u8,int,int *,int *,Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607327)

<a id="sym-604380"></a>

## sqlite3SetMakeRecordP5

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21292 · prototype

```
SQLITE_PRIVATE void sqlite3SetMakeRecordP5(Vdbe *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607328)

<a id="sym-604381"></a>

## sqlite3CompleteInsertion

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21296 · prototype

```
SQLITE_PRIVATE void sqlite3CompleteInsertion(Parse *,Table *,int,int,int,int *,int,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607330)

<a id="sym-604382"></a>

## sqlite3OpenTableAndIndices

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21297 · prototype

```
SQLITE_PRIVATE int sqlite3OpenTableAndIndices(Parse *,Table *,int,u8,int,u8 *,int *,int *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607331)

<a id="sym-604383"></a>

## sqlite3BeginWriteOperation

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21298 · prototype

```
SQLITE_PRIVATE void sqlite3BeginWriteOperation(Parse *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607162)

<a id="sym-604384"></a>

## sqlite3MultiWrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21299 · prototype

```
SQLITE_PRIVATE void sqlite3MultiWrite(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607163)

<a id="sym-604385"></a>

## sqlite3MayAbort

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21300 · prototype

```
SQLITE_PRIVATE void sqlite3MayAbort(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607164)

<a id="sym-604386"></a>

## sqlite3HaltConstraint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21301 · prototype

```
SQLITE_PRIVATE void sqlite3HaltConstraint(Parse *,int,int,char *,i8,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607165)

<a id="sym-604387"></a>

## sqlite3UniqueConstraint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21302 · prototype

```
SQLITE_PRIVATE void sqlite3UniqueConstraint(Parse *,int,Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607166)

<a id="sym-604388"></a>

## sqlite3RowidConstraint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21303 · prototype

```
SQLITE_PRIVATE void sqlite3RowidConstraint(Parse *,int,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607167)

<a id="sym-604389"></a>

## sqlite3ExprDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21304 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprDup(sqlite3 *,const Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606848)

<a id="sym-604390"></a>

## sqlite3ExprListDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21305 · prototype

```
SQLITE_PRIVATE ExprList * sqlite3ExprListDup(sqlite3 *,const ExprList *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606849)

<a id="sym-604391"></a>

## sqlite3SrcListDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21306 · prototype

```
SQLITE_PRIVATE SrcList * sqlite3SrcListDup(sqlite3 *,const SrcList *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606850)

<a id="sym-604392"></a>

## sqlite3IdListDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21307 · prototype

```
SQLITE_PRIVATE IdList * sqlite3IdListDup(sqlite3 *,const IdList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606851)

<a id="sym-604393"></a>

## sqlite3SelectDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21308 · prototype

```
SQLITE_PRIVATE Select * sqlite3SelectDup(sqlite3 *,const Select *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-604394"></a>

## sqlite3FunctionSearch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21309 · prototype

```
SQLITE_PRIVATE FuncDef * sqlite3FunctionSearch(int,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607188)

<a id="sym-604395"></a>

## sqlite3InsertBuiltinFuncs

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21310 · prototype

```
SQLITE_PRIVATE void sqlite3InsertBuiltinFuncs(FuncDef *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607189)

<a id="sym-604396"></a>

## sqlite3FindFunction

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21311 · prototype

```
SQLITE_PRIVATE FuncDef * sqlite3FindFunction(sqlite3 *,const char *,int,u8,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607190)

<a id="sym-604397"></a>

## sqlite3QuoteValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21312 · prototype

```
SQLITE_PRIVATE void sqlite3QuoteValue(StrAccum *,sqlite3_value *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607235)

<a id="sym-604398"></a>

## sqlite3RegisterBuiltinFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21313 · prototype

```
SQLITE_PRIVATE void sqlite3RegisterBuiltinFunctions(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607285)

<a id="sym-604399"></a>

## sqlite3RegisterDateTimeFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21314 · prototype

```
SQLITE_PRIVATE void sqlite3RegisterDateTimeFunctions(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604844)

<a id="sym-604400"></a>

## sqlite3RegisterJsonFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21315 · prototype

```
SQLITE_PRIVATE void sqlite3RegisterJsonFunctions(void)
```

[Разбор связанной реализации](symbols-0609.md#sym-608606)

<a id="sym-604401"></a>

## sqlite3RegisterPerConnectionBuiltinFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21316 · prototype

```
SQLITE_PRIVATE void sqlite3RegisterPerConnectionBuiltinFunctions(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607270)

<a id="sym-604402"></a>

## sqlite3JsonTableFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21318 · prototype

```
SQLITE_PRIVATE int sqlite3JsonTableFunctions(sqlite3 *)
```

[Разбор связанной реализации](symbols-0609.md#sym-608607)

<a id="sym-604403"></a>

## sqlite3SafetyCheckOk

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21320 · prototype

```
SQLITE_PRIVATE int sqlite3SafetyCheckOk(sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605210)

<a id="sym-604404"></a>

## sqlite3SafetyCheckSickOrOk

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21321 · prototype

```
SQLITE_PRIVATE int sqlite3SafetyCheckSickOrOk(sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605211)

<a id="sym-604405"></a>

## sqlite3ChangeCookie

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21322 · prototype

```
SQLITE_PRIVATE void sqlite3ChangeCookie(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607102)

<a id="sym-604406"></a>

## sqlite3WithDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21323 · prototype

```
SQLITE_PRIVATE With * sqlite3WithDup(sqlite3 * db,With * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606844)

<a id="sym-604407"></a>

## sqlite3MaterializeView

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21326 · prototype

```
SQLITE_PRIVATE void sqlite3MaterializeView(Parse *,Table *,Expr *,ExprList *,Expr *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607198)

<a id="sym-604408"></a>

## sqlite3BeginTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21330 · prototype

```
SQLITE_PRIVATE void sqlite3BeginTrigger(Parse *,Token *,Token *,int,int,IdList *,SrcList *,Expr *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607503)

<a id="sym-604409"></a>

## sqlite3FinishTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21332 · prototype

```
SQLITE_PRIVATE void sqlite3FinishTrigger(Parse *,TriggerStep *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607504)

<a id="sym-604410"></a>

## sqlite3DropTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21333 · prototype

```
SQLITE_PRIVATE void sqlite3DropTrigger(Parse *,SrcList *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607512)

<a id="sym-604411"></a>

## sqlite3DropTriggerPtr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21334 · prototype

```
SQLITE_PRIVATE void sqlite3DropTriggerPtr(Parse *,Trigger *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607514)

<a id="sym-604412"></a>

## sqlite3TriggersExist

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21335 · prototype

```
SQLITE_PRIVATE Trigger * sqlite3TriggersExist(Parse *,Table *,int,ExprList *,int * pMask)
```

[Разбор связанной реализации](symbols-0608.md#sym-607519)

<a id="sym-604413"></a>

## sqlite3TriggerList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21336 · prototype

```
SQLITE_PRIVATE Trigger * sqlite3TriggerList(Parse *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607502)

<a id="sym-604414"></a>

## sqlite3CodeRowTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21337 · prototype

```
SQLITE_PRIVATE void sqlite3CodeRowTrigger(Parse *,Trigger *,int,ExprList *,int,Table *,int,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607533)

<a id="sym-604415"></a>

## sqlite3CodeRowTriggerDirect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21339 · prototype

```
SQLITE_PRIVATE void sqlite3CodeRowTriggerDirect(Parse *,Trigger *,Table *,int,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607532)

<a id="sym-604416"></a>

## sqliteViewTriggers

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21340 · prototype

```
void sqliteViewTriggers(Parse *,Table *,Expr *,int,ExprList *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604417"></a>

## sqlite3DeleteTriggerStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21341 · prototype

```
SQLITE_PRIVATE void sqlite3DeleteTriggerStep(sqlite3 *,TriggerStep *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607501)

<a id="sym-604418"></a>

## sqlite3TriggerSelectStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21342 · prototype

```
SQLITE_PRIVATE TriggerStep * sqlite3TriggerSelectStep(sqlite3 *,Select *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607506)

<a id="sym-604419"></a>

## sqlite3TriggerInsertStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21344 · prototype

```
SQLITE_PRIVATE TriggerStep * sqlite3TriggerInsertStep(Parse *,Token *,IdList *,Select *,u8,Upsert *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607508)

<a id="sym-604420"></a>

## sqlite3TriggerUpdateStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21347 · prototype

```
SQLITE_PRIVATE TriggerStep * sqlite3TriggerUpdateStep(Parse *,Token *,SrcList *,ExprList *,Expr *,u8,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607509)

<a id="sym-604421"></a>

## sqlite3TriggerDeleteStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21349 · prototype

```
SQLITE_PRIVATE TriggerStep * sqlite3TriggerDeleteStep(Parse *,Token *,Expr *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607510)

<a id="sym-604422"></a>

## sqlite3DeleteTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21351 · prototype

```
SQLITE_PRIVATE void sqlite3DeleteTrigger(sqlite3 *,Trigger *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607511)

<a id="sym-604423"></a>

## sqlite3UnlinkAndDeleteTrigger

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21352 · prototype

```
SQLITE_PRIVATE void sqlite3UnlinkAndDeleteTrigger(sqlite3 *,int,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607515)

<a id="sym-604424"></a>

## sqlite3TriggerColmask

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21353 · prototype

```
SQLITE_PRIVATE u32 sqlite3TriggerColmask(Parse *,Trigger *,ExprList *,int,int,Table *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607534)

<a id="sym-604425"></a>

## sqlite3TriggerStepSrc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21354 · prototype

```
SQLITE_PRIVATE SrcList * sqlite3TriggerStepSrc(Parse *,TriggerStep *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607520)

<a id="sym-604426"></a>

## sqlite3JoinType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21371 · prototype

```
SQLITE_PRIVATE int sqlite3JoinType(Parse *,Token *,Token *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607400)

<a id="sym-604427"></a>

## sqlite3ColumnIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21372 · prototype

```
SQLITE_PRIVATE int sqlite3ColumnIndex(Table * pTab,const char * zCol)
```

[Разбор связанной реализации](symbols-0608.md#sym-607401)

<a id="sym-604428"></a>

## sqlite3SrcItemColumnUsed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21373 · prototype

```
SQLITE_PRIVATE void sqlite3SrcItemColumnUsed(SrcItem *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607402)

<a id="sym-604429"></a>

## sqlite3SetJoinExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21374 · prototype

```
SQLITE_PRIVATE void sqlite3SetJoinExpr(Expr *,int,u32)
```

[Разбор связанной реализации](symbols-0608.md#sym-607404)

<a id="sym-604430"></a>

## sqlite3CreateForeignKey

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21375 · prototype

```
SQLITE_PRIVATE void sqlite3CreateForeignKey(Parse *,ExprList *,Token *,ExprList *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607131)

<a id="sym-604431"></a>

## sqlite3DeferForeignKey

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21376 · prototype

```
SQLITE_PRIVATE void sqlite3DeferForeignKey(Parse *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607132)

<a id="sym-604432"></a>

## sqlite3AuthRead

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21378 · prototype

```
SQLITE_PRIVATE void sqlite3AuthRead(Parse *,Expr *,Schema *,SrcList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607045)

<a id="sym-604433"></a>

## sqlite3AuthCheck

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21379 · prototype

```
SQLITE_PRIVATE int sqlite3AuthCheck(Parse *,int,const char *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607046)

<a id="sym-604434"></a>

## sqlite3AuthContextPush

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21380 · prototype

```
SQLITE_PRIVATE void sqlite3AuthContextPush(Parse *,AuthContext *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607047)

<a id="sym-604435"></a>

## sqlite3AuthContextPop

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21381 · prototype

```
SQLITE_PRIVATE void sqlite3AuthContextPop(AuthContext *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607048)

<a id="sym-604436"></a>

## sqlite3AuthReadCol

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21382 · prototype

```
SQLITE_PRIVATE int sqlite3AuthReadCol(Parse *,const char *,const char *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607044)

<a id="sym-604437"></a>

## sqlite3DbIsNamed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21389 · prototype

```
SQLITE_PRIVATE int sqlite3DbIsNamed(sqlite3 * db,int iDb,const char * zName)
```

[Разбор связанной реализации](symbols-0608.md#sym-607029)

<a id="sym-604438"></a>

## sqlite3Attach

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21390 · prototype

```
SQLITE_PRIVATE void sqlite3Attach(Parse *,Expr *,Expr *,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607034)

<a id="sym-604439"></a>

## sqlite3Detach

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21391 · prototype

```
SQLITE_PRIVATE void sqlite3Detach(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607033)

<a id="sym-604440"></a>

## sqlite3FixInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21392 · prototype

```
SQLITE_PRIVATE void sqlite3FixInit(DbFixer *,Parse *,int,const char *,const Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607037)

<a id="sym-604441"></a>

## sqlite3FixSrcList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21393 · prototype

```
SQLITE_PRIVATE int sqlite3FixSrcList(DbFixer *,SrcList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607038)

<a id="sym-604442"></a>

## sqlite3FixSelect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21394 · prototype

```
SQLITE_PRIVATE int sqlite3FixSelect(DbFixer *,Select *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607039)

<a id="sym-604443"></a>

## sqlite3FixExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21395 · prototype

```
SQLITE_PRIVATE int sqlite3FixExpr(DbFixer *,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607040)

<a id="sym-604444"></a>

## sqlite3FixTriggerStep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21396 · prototype

```
SQLITE_PRIVATE int sqlite3FixTriggerStep(DbFixer *,TriggerStep *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607041)

<a id="sym-604445"></a>

## sqlite3RealSameAsInt

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21398 · prototype

```
SQLITE_PRIVATE int sqlite3RealSameAsInt(double,sqlite3_int64)
```

[Разбор связанной реализации](symbols-0607.md#sym-606283)

<a id="sym-604446"></a>

## sqlite3RealToI64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21399 · prototype

```
SQLITE_PRIVATE i64 sqlite3RealToI64(double)
```

[Разбор связанной реализации](symbols-0607.md#sym-606284)

<a id="sym-604447"></a>

## sqlite3Int64ToText

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21400 · prototype

```
SQLITE_PRIVATE int sqlite3Int64ToText(i64,char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605192)

<a id="sym-604448"></a>

## sqlite3AtoF

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21401 · prototype

```
SQLITE_PRIVATE int sqlite3AtoF(const char * z,double *,int,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605191)

<a id="sym-604449"></a>

## sqlite3GetInt32

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21402 · prototype

```
SQLITE_PRIVATE int sqlite3GetInt32(const char *,int *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605196)

<a id="sym-604450"></a>

## sqlite3GetUInt32

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21403 · prototype

```
SQLITE_PRIVATE int sqlite3GetUInt32(const char *,u32 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605199)

<a id="sym-604451"></a>

## sqlite3Atoi

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21404 · prototype

```
SQLITE_PRIVATE int sqlite3Atoi(const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605197)

<a id="sym-604452"></a>

## sqlite3Utf16ByteLen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21406 · prototype

```
SQLITE_PRIVATE int sqlite3Utf16ByteLen(const void * pData,int nByte,int nChar)
```

[Разбор связанной реализации](symbols-0606.md#sym-605166)

<a id="sym-604453"></a>

## sqlite3Utf8CharLen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21408 · prototype

```
SQLITE_PRIVATE int sqlite3Utf8CharLen(const char * pData,int nByte)
```

[Разбор связанной реализации](symbols-0606.md#sym-605163)

<a id="sym-604454"></a>

## sqlite3Utf8Read

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21409 · prototype

```
SQLITE_PRIVATE u32 sqlite3Utf8Read(const u8 **)
```

[Одноимённые определения макроса](macros.md#macro-2348)

<a id="sym-604455"></a>

## sqlite3Utf8ReadLimited

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21410 · prototype

```
SQLITE_PRIVATE int sqlite3Utf8ReadLimited(const u8 *,int,u32 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605160)

<a id="sym-604456"></a>

## sqlite3LogEst

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21411 · prototype

```
SQLITE_PRIVATE LogEst sqlite3LogEst(u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605218)

<a id="sym-604457"></a>

## sqlite3LogEstAdd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21412 · prototype

```
SQLITE_PRIVATE LogEst sqlite3LogEstAdd(LogEst,LogEst)
```

[Разбор связанной реализации](symbols-0606.md#sym-605217)

<a id="sym-604458"></a>

## sqlite3LogEstFromDouble

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21413 · prototype

```
SQLITE_PRIVATE LogEst sqlite3LogEstFromDouble(double)
```

[Разбор связанной реализации](symbols-0606.md#sym-605219)

<a id="sym-604459"></a>

## sqlite3LogEstToInt

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21414 · prototype

```
SQLITE_PRIVATE u64 sqlite3LogEstToInt(LogEst)
```

[Разбор связанной реализации](symbols-0606.md#sym-605220)

<a id="sym-604460"></a>

## sqlite3VListAdd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21415 · prototype

```
SQLITE_PRIVATE VList * sqlite3VListAdd(sqlite3 *,VList *,const char *,int,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605221)

<a id="sym-604461"></a>

## sqlite3VListNumToName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21416 · prototype

```
SQLITE_PRIVATE const char * sqlite3VListNumToName(VList *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605222)

<a id="sym-604462"></a>

## sqlite3VListNameToNum

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21417 · prototype

```
SQLITE_PRIVATE int sqlite3VListNameToNum(VList *,const char *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605223)

<a id="sym-604463"></a>

## sqlite3PutVarint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21424 · prototype

```
SQLITE_PRIVATE int sqlite3PutVarint(unsigned char *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605201)

Комментарий исходника

```
* Routines to read and write variable-length integers.  These used to
* be defined locally, but now we use the varint routines in the util.c
* file.
```

<a id="sym-604464"></a>

## sqlite3GetVarint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21425 · prototype

```
SQLITE_PRIVATE u8 sqlite3GetVarint(const unsigned char *,u64 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605202)

<a id="sym-604465"></a>

## sqlite3GetVarint32

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21426 · prototype

```
SQLITE_PRIVATE u8 sqlite3GetVarint32(const unsigned char *,u32 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605203)

<a id="sym-604466"></a>

## sqlite3VarintLen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21427 · prototype

```
SQLITE_PRIVATE int sqlite3VarintLen(u64 v)
```

[Разбор связанной реализации](symbols-0606.md#sym-605204)

<a id="sym-604467"></a>

## sqlite3IndexAffinityStr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21445 · prototype

```
SQLITE_PRIVATE const char * sqlite3IndexAffinityStr(sqlite3 *,Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607306)

<a id="sym-604468"></a>

## sqlite3TableAffinityStr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21446 · prototype

```
SQLITE_PRIVATE char * sqlite3TableAffinityStr(sqlite3 *,const Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607307)

<a id="sym-604469"></a>

## sqlite3TableAffinity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21447 · prototype

```
SQLITE_PRIVATE void sqlite3TableAffinity(Vdbe *,Table *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607308)

<a id="sym-604470"></a>

## sqlite3CompareAffinity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21448 · prototype

```
SQLITE_PRIVATE char sqlite3CompareAffinity(const Expr * pExpr,char aff2)
```

[Разбор связанной реализации](symbols-0607.md#sym-606798)

<a id="sym-604471"></a>

## sqlite3IndexAffinityOk

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21449 · prototype

```
SQLITE_PRIVATE int sqlite3IndexAffinityOk(const Expr * pExpr,char idx_affinity)
```

[Разбор связанной реализации](symbols-0607.md#sym-606800)

<a id="sym-604472"></a>

## sqlite3TableColumnAffinity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21450 · prototype

```
SQLITE_PRIVATE char sqlite3TableColumnAffinity(const Table *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606788)

<a id="sym-604473"></a>

## sqlite3ExprAffinity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21451 · prototype

```
SQLITE_PRIVATE char sqlite3ExprAffinity(const Expr * pExpr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606789)

<a id="sym-604474"></a>

## sqlite3ExprDataType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21452 · prototype

```
SQLITE_PRIVATE int sqlite3ExprDataType(const Expr * pExpr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606790)

<a id="sym-604475"></a>

## sqlite3Atoi64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21453 · prototype

```
SQLITE_PRIVATE int sqlite3Atoi64(const char *,i64 *,int,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605194)

<a id="sym-604476"></a>

## sqlite3DecOrHexToI64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21454 · prototype

```
SQLITE_PRIVATE int sqlite3DecOrHexToI64(const char *,i64 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605195)

<a id="sym-604477"></a>

## sqlite3ErrorWithMsg

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21455 · prototype

```
SQLITE_PRIVATE void sqlite3ErrorWithMsg(sqlite3 *,int,const char *,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605177)

<a id="sym-604478"></a>

## sqlite3Error

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21456 · prototype

```
SQLITE_PRIVATE void sqlite3Error(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605174)

<a id="sym-604479"></a>

## sqlite3ErrorClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21457 · prototype

```
SQLITE_PRIVATE void sqlite3ErrorClear(sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605175)

<a id="sym-604480"></a>

## sqlite3SystemError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21458 · prototype

```
SQLITE_PRIVATE void sqlite3SystemError(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605176)

<a id="sym-604481"></a>

## sqlite3HexToBlob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21460 · prototype

```
SQLITE_PRIVATE void * sqlite3HexToBlob(sqlite3 *,const char * z,int n)
```

[Разбор связанной реализации](symbols-0606.md#sym-605208)

<a id="sym-604482"></a>

## sqlite3HexToInt

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21462 · prototype

```
SQLITE_PRIVATE u8 sqlite3HexToInt(int h)
```

[Разбор связанной реализации](symbols-0606.md#sym-605207)

<a id="sym-604483"></a>

## sqlite3TwoPartName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21463 · prototype

```
SQLITE_PRIVATE int sqlite3TwoPartName(Parse *,Token *,Token *,Token **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607080)

<a id="sym-604484"></a>

## sqlite3ErrName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21466 · prototype

```
SQLITE_PRIVATE const char * sqlite3ErrName(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607920)

<a id="sym-604485"></a>

## sqlite3MemdbInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21470 · prototype

```
SQLITE_PRIVATE int sqlite3MemdbInit(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605637)

<a id="sym-604486"></a>

## sqlite3IsMemdb

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21471 · prototype

```
SQLITE_PRIVATE int sqlite3IsMemdb(const sqlite3_vfs *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605636)

<a id="sym-604487"></a>

## sqlite3ErrStr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21476 · prototype

```
SQLITE_PRIVATE const char * sqlite3ErrStr(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607921)

<a id="sym-604488"></a>

## sqlite3ReadSchema

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21477 · prototype

```
SQLITE_PRIVATE int sqlite3ReadSchema(Parse * pParse)
```

[Разбор связанной реализации](symbols-0608.md#sym-607378)

<a id="sym-604489"></a>

## sqlite3FindCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21478 · prototype

```
SQLITE_PRIVATE CollSeq * sqlite3FindCollSeq(sqlite3 *,u8 enc,const char *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607183)

<a id="sym-604490"></a>

## sqlite3IsBinary

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21479 · prototype

```
SQLITE_PRIVATE int sqlite3IsBinary(const CollSeq *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607902)

<a id="sym-604491"></a>

## sqlite3LocateCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21480 · prototype

```
SQLITE_PRIVATE CollSeq * sqlite3LocateCollSeq(Parse * pParse,const char * zName)
```

[Разбор связанной реализации](symbols-0608.md#sym-607186)

<a id="sym-604492"></a>

## sqlite3SetTextEncoding

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21481 · prototype

```
SQLITE_PRIVATE void sqlite3SetTextEncoding(sqlite3 * db,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607184)

<a id="sym-604493"></a>

## sqlite3ExprCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21482 · prototype

```
SQLITE_PRIVATE CollSeq * sqlite3ExprCollSeq(Parse * pParse,const Expr * pExpr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606795)

<a id="sym-604494"></a>

## sqlite3ExprNNCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21483 · prototype

```
SQLITE_PRIVATE CollSeq * sqlite3ExprNNCollSeq(Parse * pParse,const Expr * pExpr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606796)

<a id="sym-604495"></a>

## sqlite3ExprCollSeqMatch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21484 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCollSeqMatch(Parse *,const Expr *,const Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606797)

<a id="sym-604496"></a>

## sqlite3ExprAddCollateToken

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21485 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprAddCollateToken(const Parse * pParse,Expr *,const Token *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606791)

<a id="sym-604497"></a>

## sqlite3ExprAddCollateString

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21486 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprAddCollateString(const Parse *,Expr *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606792)

<a id="sym-604498"></a>

## sqlite3ExprSkipCollate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21487 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprSkipCollate(Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606793)

<a id="sym-604499"></a>

## sqlite3ExprSkipCollateAndLikely

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21488 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprSkipCollateAndLikely(Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606794)

<a id="sym-604500"></a>

## sqlite3CheckCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21489 · prototype

```
SQLITE_PRIVATE int sqlite3CheckCollSeq(Parse *,CollSeq *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607181)

<a id="sym-604501"></a>

## sqlite3WritableSchema

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21490 · prototype

```
SQLITE_PRIVATE int sqlite3WritableSchema(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607081)

<a id="sym-604502"></a>

## sqlite3CheckObjectName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21491 · prototype

```
SQLITE_PRIVATE int sqlite3CheckObjectName(Parse *,const char *,const char *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607082)

<a id="sym-604503"></a>

## sqlite3VdbeSetChanges

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21492 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSetChanges(sqlite3 *,i64)
```

[Разбор связанной реализации](symbols-0607.md#sym-606475)

<a id="sym-604504"></a>

## sqlite3AddInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21493 · prototype

```
SQLITE_PRIVATE int sqlite3AddInt64(i64 *,i64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605212)

<a id="sym-604505"></a>

## sqlite3SubInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21494 · prototype

```
SQLITE_PRIVATE int sqlite3SubInt64(i64 *,i64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605213)

<a id="sym-604506"></a>

## sqlite3MulInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21495 · prototype

```
SQLITE_PRIVATE int sqlite3MulInt64(i64 *,i64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605214)

<a id="sym-604507"></a>

## sqlite3AbsInt32

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21496 · prototype

```
SQLITE_PRIVATE int sqlite3AbsInt32(int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605215)

<a id="sym-604508"></a>

## sqlite3FileSuffix3

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21498 · prototype

```
SQLITE_PRIVATE void sqlite3FileSuffix3(const char *,char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605216)

<a id="sym-604509"></a>

## sqlite3GetBoolean

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21502 · prototype

```
SQLITE_PRIVATE u8 sqlite3GetBoolean(const char * z,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607344)

<a id="sym-604510"></a>

## sqlite3ValueText

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21504 · prototype

```
SQLITE_PRIVATE const void * sqlite3ValueText(sqlite3_value *,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606310)

<a id="sym-604511"></a>

## sqlite3ValueIsOfClass

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21505 · prototype

```
SQLITE_PRIVATE int sqlite3ValueIsOfClass(const sqlite3_value *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-604512"></a>

## sqlite3ValueBytes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21506 · prototype

```
SQLITE_PRIVATE int sqlite3ValueBytes(sqlite3_value *,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606325)

<a id="sym-604513"></a>

## sqlite3ValueSetStr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21507 · prototype

```
SQLITE_PRIVATE void sqlite3ValueSetStr(sqlite3_value *,int,const void *,u8,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35362](symbols-0606.md#sym-605177) · [строка 84594](symbols-0607.md#sym-606315) · [строка 88500](symbols-0607.md#sym-606440) · [строка 127787](symbols-0608.md#sym-607179)

<a id="sym-604514"></a>

## sqlite3ValueSetNull

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21509 · prototype

```
SQLITE_PRIVATE void sqlite3ValueSetNull(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606289)

<a id="sym-604515"></a>

## sqlite3ValueFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21510 · prototype

```
SQLITE_PRIVATE void sqlite3ValueFree(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606323)

<a id="sym-604516"></a>

## sqlite3ResultIntReal

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21512 · prototype

```
SQLITE_PRIVATE void sqlite3ResultIntReal(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606535)

<a id="sym-604517"></a>

## sqlite3ValueNew

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21514 · prototype

```
SQLITE_PRIVATE sqlite3_value * sqlite3ValueNew(sqlite3 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606312)

<a id="sym-604518"></a>

## sqlite3Utf16to8

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21516 · prototype

```
SQLITE_PRIVATE char * sqlite3Utf16to8(sqlite3 *,const void *,int,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605165)

<a id="sym-604519"></a>

## sqlite3ValueFromExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21518 · prototype

```
SQLITE_PRIVATE int sqlite3ValueFromExpr(sqlite3 *,const Expr *,u8,u8,sqlite3_value **)
```

[Разбор связанной реализации](symbols-0607.md#sym-606316)

<a id="sym-604520"></a>

## sqlite3ValueApplyAffinity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21519 · prototype

```
SQLITE_PRIVATE void sqlite3ValueApplyAffinity(sqlite3_value *,u8,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606633)

<a id="sym-604521"></a>

## sqlite3RootPageMoved

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21540 · prototype

```
SQLITE_PRIVATE void sqlite3RootPageMoved(sqlite3 *,int,Pgno,Pgno)
```

[Разбор связанной реализации](symbols-0608.md#sym-607123)

<a id="sym-604522"></a>

## sqlite3Reindex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21541 · prototype

```
SQLITE_PRIVATE void sqlite3Reindex(Parse *,Token *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607171)

<a id="sym-604523"></a>

## sqlite3AlterFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21542 · prototype

```
SQLITE_PRIVATE void sqlite3AlterFunctions(void)
```

[Разбор связанной реализации](symbols-0607.md#sym-606999)

<a id="sym-604524"></a>

## sqlite3AlterRenameTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21543 · prototype

```
SQLITE_PRIVATE void sqlite3AlterRenameTable(Parse *,SrcList *,Token *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606961)

<a id="sym-604525"></a>

## sqlite3AlterRenameColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21544 · prototype

```
SQLITE_PRIVATE void sqlite3AlterRenameColumn(Parse *,SrcList *,Token *,Token *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606966)

<a id="sym-604526"></a>

## sqlite3GetToken

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21545 · prototype

```
SQLITE_PRIVATE int sqlite3GetToken(const unsigned char *,int *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607876)

<a id="sym-604527"></a>

## sqlite3NestedParse

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21546 · prototype

```
SQLITE_PRIVATE void sqlite3NestedParse(Parse *,const char *,...)
```

[Разбор связанной реализации](symbols-0608.md#sym-607054)

<a id="sym-604528"></a>

## sqlite3ExpirePreparedStatements

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21547 · prototype

```
SQLITE_PRIVATE void sqlite3ExpirePreparedStatements(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606477)

<a id="sym-604529"></a>

## sqlite3CodeRhsOfIN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21548 · prototype

```
SQLITE_PRIVATE void sqlite3CodeRhsOfIN(Parse *,Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606896)

<a id="sym-604530"></a>

## sqlite3CodeSubselect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21549 · prototype

```
SQLITE_PRIVATE int sqlite3CodeSubselect(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606897)

<a id="sym-604531"></a>

## sqlite3SelectPrep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21550 · prototype

```
SQLITE_PRIVATE void sqlite3SelectPrep(Parse *,Select *,NameContext *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607479)

<a id="sym-604532"></a>

## sqlite3ExpandSubquery

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21551 · prototype

```
SQLITE_PRIVATE int sqlite3ExpandSubquery(Parse *,SrcItem *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607472)

<a id="sym-604533"></a>

## sqlite3SelectWrongNumTermsError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21552 · prototype

```
SQLITE_PRIVATE void sqlite3SelectWrongNumTermsError(Parse * pParse,Select * p)
```

[Разбор связанной реализации](symbols-0608.md#sym-607438)

<a id="sym-604534"></a>

## sqlite3MatchEName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21553 · prototype

```
SQLITE_PRIVATE int sqlite3MatchEName(const struct ExprList_item *,const char *,const char *,const char *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606763)

<a id="sym-604535"></a>

## sqlite3ExprColUsed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21560 · prototype

```
SQLITE_PRIVATE Bitmask sqlite3ExprColUsed(Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606765)

<a id="sym-604536"></a>

## sqlite3StrIHash

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21561 · prototype

```
SQLITE_PRIVATE u8 sqlite3StrIHash(const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605189)

<a id="sym-604537"></a>

## sqlite3ResolveExprNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21562 · prototype

```
SQLITE_PRIVATE int sqlite3ResolveExprNames(NameContext *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606782)

<a id="sym-604538"></a>

## sqlite3ResolveExprListNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21563 · prototype

```
SQLITE_PRIVATE int sqlite3ResolveExprListNames(NameContext *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606783)

<a id="sym-604539"></a>

## sqlite3ResolveSelectNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21564 · prototype

```
SQLITE_PRIVATE void sqlite3ResolveSelectNames(Parse *,Select *,NameContext *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606784)

<a id="sym-604540"></a>

## sqlite3ResolveSelfReference

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21565 · prototype

```
SQLITE_PRIVATE int sqlite3ResolveSelfReference(Parse *,Table *,int,Expr *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606785)

<a id="sym-604541"></a>

## sqlite3ResolveOrderGroupBy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21566 · prototype

```
SQLITE_PRIVATE int sqlite3ResolveOrderGroupBy(Parse *,Select *,ExprList *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606777)

<a id="sym-604542"></a>

## sqlite3ColumnDefault

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21567 · prototype

```
SQLITE_PRIVATE void sqlite3ColumnDefault(Vdbe *,Table *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607536)

<a id="sym-604543"></a>

## sqlite3AlterFinishAddColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21568 · prototype

```
SQLITE_PRIVATE void sqlite3AlterFinishAddColumn(Parse *,Token *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606963)

<a id="sym-604544"></a>

## sqlite3AlterBeginAddColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21569 · prototype

```
SQLITE_PRIVATE void sqlite3AlterBeginAddColumn(Parse *,SrcList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606964)

<a id="sym-604545"></a>

## sqlite3AlterDropColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21570 · prototype

```
SQLITE_PRIVATE void sqlite3AlterDropColumn(Parse *,SrcList *,const Token *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606998)

<a id="sym-604546"></a>

## sqlite3RenameTokenMap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21571 · prototype

```
SQLITE_PRIVATE const void * sqlite3RenameTokenMap(Parse *,const void *,const Token *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606968)

<a id="sym-604547"></a>

## sqlite3RenameTokenRemap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21572 · prototype

```
SQLITE_PRIVATE void sqlite3RenameTokenRemap(Parse *,const void * pTo,const void * pFrom)
```

[Разбор связанной реализации](symbols-0607.md#sym-606969)

<a id="sym-604548"></a>

## sqlite3RenameExprUnmap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21573 · prototype

```
SQLITE_PRIVATE void sqlite3RenameExprUnmap(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606974)

<a id="sym-604549"></a>

## sqlite3RenameExprlistUnmap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21574 · prototype

```
SQLITE_PRIVATE void sqlite3RenameExprlistUnmap(Parse *,ExprList *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606975)

<a id="sym-604550"></a>

## sqlite3GetCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21575 · prototype

```
SQLITE_PRIVATE CollSeq * sqlite3GetCollSeq(Parse *,u8,CollSeq *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607185)

<a id="sym-604551"></a>

## sqlite3AffinityType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21576 · prototype

```
SQLITE_PRIVATE char sqlite3AffinityType(const char *,Column *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607094)

<a id="sym-604552"></a>

## sqlite3Analyze

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21577 · prototype

```
SQLITE_PRIVATE void sqlite3Analyze(Parse *,Token *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607019)

<a id="sym-604553"></a>

## sqlite3InvokeBusyHandler

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21578 · prototype

```
SQLITE_PRIVATE int sqlite3InvokeBusyHandler(BusyHandler *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607923)

<a id="sym-604554"></a>

## sqlite3FindDb

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21579 · prototype

```
SQLITE_PRIVATE int sqlite3FindDb(sqlite3 *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607079)

<a id="sym-604555"></a>

## sqlite3FindDbName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21580 · prototype

```
SQLITE_PRIVATE int sqlite3FindDbName(sqlite3 *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607078)

<a id="sym-604556"></a>

## sqlite3AnalysisLoad

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21581 · prototype

```
SQLITE_PRIVATE int sqlite3AnalysisLoad(sqlite3 *,int iDB)
```

[Разбор связанной реализации](symbols-0608.md#sym-607027)

<a id="sym-604557"></a>

## sqlite3DeleteIndexSamples

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21582 · prototype

```
SQLITE_PRIVATE void sqlite3DeleteIndexSamples(sqlite3 *,Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607022)

<a id="sym-604558"></a>

## sqlite3DefaultRowEst

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21583 · prototype

```
SQLITE_PRIVATE void sqlite3DefaultRowEst(Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607137)

<a id="sym-604559"></a>

## sqlite3RegisterLikeFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21584 · prototype

```
SQLITE_PRIVATE void sqlite3RegisterLikeFunctions(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607271)

<a id="sym-604560"></a>

## sqlite3IsLikeFunction

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21585 · prototype

```
SQLITE_PRIVATE int sqlite3IsLikeFunction(sqlite3 *,Expr *,int *,char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607272)

<a id="sym-604561"></a>

## sqlite3SchemaClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21586 · prototype

```
SQLITE_PRIVATE void sqlite3SchemaClear(void *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607191)

<a id="sym-604562"></a>

## sqlite3SchemaGet

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21587 · prototype

```
SQLITE_PRIVATE Schema * sqlite3SchemaGet(sqlite3 *,Btree *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607192)

<a id="sym-604563"></a>

## sqlite3SchemaToIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21588 · prototype

```
SQLITE_PRIVATE int sqlite3SchemaToIndex(sqlite3 * db,Schema *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607380)

<a id="sym-604564"></a>

## sqlite3KeyInfoAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21589 · prototype

```
SQLITE_PRIVATE KeyInfo * sqlite3KeyInfoAlloc(sqlite3 *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607415)

<a id="sym-604565"></a>

## sqlite3KeyInfoUnref

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21590 · prototype

```
SQLITE_PRIVATE void sqlite3KeyInfoUnref(KeyInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607416)

<a id="sym-604566"></a>

## sqlite3KeyInfoRef

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21591 · prototype

```
SQLITE_PRIVATE KeyInfo * sqlite3KeyInfoRef(KeyInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607417)

<a id="sym-604567"></a>

## sqlite3KeyInfoOfIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21592 · prototype

```
SQLITE_PRIVATE KeyInfo * sqlite3KeyInfoOfIndex(Parse *,Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607172)

<a id="sym-604568"></a>

## sqlite3KeyInfoFromExprList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21593 · prototype

```
SQLITE_PRIVATE KeyInfo * sqlite3KeyInfoFromExprList(Parse *,ExprList *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607419)

<a id="sym-604569"></a>

## sqlite3SelectOpName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21594 · prototype

```
SQLITE_PRIVATE const char * sqlite3SelectOpName(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607420)

<a id="sym-604570"></a>

## sqlite3HasExplicitNulls

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21595 · prototype

```
SQLITE_PRIVATE int sqlite3HasExplicitNulls(Parse *,ExprList *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607135)

<a id="sym-604571"></a>

## sqlite3KeyInfoIsWriteable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21598 · prototype

```
SQLITE_PRIVATE int sqlite3KeyInfoIsWriteable(KeyInfo *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607418)

<a id="sym-604572"></a>

## sqlite3CreateFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21600 · prototype

```
SQLITE_PRIVATE int sqlite3CreateFunc(sqlite3 *,const char *,int,int,void *,void (*)(sqlite3_context *,int,sqlite3_value **),void (*)(sqlite3_context *,int,sqlite3_value **),void (*)(sqlite3_context *),void (*)(sqlite3_context *),void (*)(sqlite3_context *,int,sqlite3_value **),FuncDestructor * pDestructor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 131584](symbols-0608.md#sym-607271)

<a id="sym-604573"></a>

## sqlite3NoopDestructor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21608 · prototype

```
SQLITE_PRIVATE void sqlite3NoopDestructor(void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606295)

<a id="sym-604574"></a>

## sqlite3OomFault

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21609 · prototype

```
SQLITE_PRIVATE void * sqlite3OomFault(sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605071)

<a id="sym-604575"></a>

## sqlite3OomClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21610 · prototype

```
SQLITE_PRIVATE void sqlite3OomClear(sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605072)

<a id="sym-604576"></a>

## sqlite3ApiExit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21611 · prototype

```
SQLITE_PRIVATE int sqlite3ApiExit(sqlite3 * db,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605074)

<a id="sym-604577"></a>

## sqlite3OpenTempDatabase

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21612 · prototype

```
SQLITE_PRIVATE int sqlite3OpenTempDatabase(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607158)

<a id="sym-604578"></a>

## sqlite3RCStrRef

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21614 · prototype

```
SQLITE_PRIVATE char * sqlite3RCStrRef(char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605108)

<a id="sym-604579"></a>

## sqlite3RCStrUnref

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21615 · prototype

```
SQLITE_PRIVATE void sqlite3RCStrUnref(void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605109)

<a id="sym-604580"></a>

## sqlite3RCStrNew

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21616 · prototype

```
SQLITE_PRIVATE char * sqlite3RCStrNew(u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605110)

<a id="sym-604581"></a>

## sqlite3RCStrResize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21617 · prototype

```
SQLITE_PRIVATE char * sqlite3RCStrResize(char *,u64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605111)

<a id="sym-604582"></a>

## sqlite3StrAccumInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21619 · prototype

```
SQLITE_PRIVATE void sqlite3StrAccumInit(StrAccum *,sqlite3 *,char *,int,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605096)

<a id="sym-604583"></a>

## sqlite3StrAccumEnlarge

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21620 · prototype

```
SQLITE_PRIVATE int sqlite3StrAccumEnlarge(StrAccum *,i64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605083)

<a id="sym-604584"></a>

## sqlite3StrAccumFinish

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21621 · prototype

```
SQLITE_PRIVATE char * sqlite3StrAccumFinish(StrAccum *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605089)

<a id="sym-604585"></a>

## sqlite3StrAccumSetError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21622 · prototype

```
SQLITE_PRIVATE void sqlite3StrAccumSetError(StrAccum *,u8)
```

[Разбор связанной реализации](symbols-0606.md#sym-605075)

<a id="sym-604586"></a>

## sqlite3ResultStrAccum

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21623 · prototype

```
SQLITE_PRIVATE void sqlite3ResultStrAccum(sqlite3_context *,StrAccum *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605090)

<a id="sym-604587"></a>

## sqlite3SelectDestInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21624 · prototype

```
SQLITE_PRIVATE void sqlite3SelectDestInit(SelectDest *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607395)

<a id="sym-604588"></a>

## sqlite3CreateColumnExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21625 · prototype

```
SQLITE_PRIVATE Expr * sqlite3CreateColumnExpr(sqlite3 *,SrcList *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606769)

<a id="sym-604589"></a>

## sqlite3RecordErrorByteOffset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21626 · prototype

```
SQLITE_PRIVATE void sqlite3RecordErrorByteOffset(sqlite3 *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605081)

<a id="sym-604590"></a>

## sqlite3RecordErrorOffsetOfExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21627 · prototype

```
SQLITE_PRIVATE void sqlite3RecordErrorOffsetOfExpr(sqlite3 *,const Expr *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605082)

<a id="sym-604591"></a>

## sqlite3BackupRestart

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21629 · prototype

```
SQLITE_PRIVATE void sqlite3BackupRestart(sqlite3_backup *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606255)

<a id="sym-604592"></a>

## sqlite3BackupUpdate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21630 · prototype

```
SQLITE_PRIVATE void sqlite3BackupUpdate(sqlite3_backup *,Pgno,const u8 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606254)

<a id="sym-604593"></a>

## sqlite3ExprCheckIN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21633 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCheckIN(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606898)

<a id="sym-604594"></a>

## sqlite3Stat4ProbeSetValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21639 · prototype

```
SQLITE_PRIVATE int sqlite3Stat4ProbeSetValue(Parse *,Index *,UnpackedRecord **,Expr *,int,int,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606318)

<a id="sym-604595"></a>

## sqlite3Stat4ValueFromExpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21641 · prototype

```
SQLITE_PRIVATE int sqlite3Stat4ValueFromExpr(Parse *,Expr *,u8,sqlite3_value **)
```

[Разбор связанной реализации](symbols-0607.md#sym-606319)

<a id="sym-604596"></a>

## sqlite3Stat4ProbeFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21642 · prototype

```
SQLITE_PRIVATE void sqlite3Stat4ProbeFree(UnpackedRecord *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606321)

<a id="sym-604597"></a>

## sqlite3Stat4Column

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21643 · prototype

```
SQLITE_PRIVATE int sqlite3Stat4Column(sqlite3 *,const void *,int,int,sqlite3_value **)
```

[Разбор связанной реализации](symbols-0607.md#sym-606320)

<a id="sym-604598"></a>

## sqlite3IndexColumnAffinity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21644 · prototype

```
SQLITE_PRIVATE char sqlite3IndexColumnAffinity(sqlite3 *,Index *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607712)

<a id="sym-604599"></a>

## sqlite3ParserAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21651 · prototype

```
SQLITE_PRIVATE void * sqlite3ParserAlloc(void * (*)(u64),Parse *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604600"></a>

## sqlite3ParserFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21652 · prototype

```
SQLITE_PRIVATE void sqlite3ParserFree(void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 180556](symbols-0608.md#sym-607877)

<a id="sym-604601"></a>

## sqlite3Parser

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21654 · prototype

```
SQLITE_PRIVATE void sqlite3Parser(void *,int,Token)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 180539](symbols-0608.md#sym-607877)

<a id="sym-604602"></a>

## sqlite3ParserFallback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21655 · prototype

```
SQLITE_PRIVATE int sqlite3ParserFallback(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607865)

<a id="sym-604603"></a>

## sqlite3ParserStackPeak

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21657 · prototype

```
SQLITE_PRIVATE int sqlite3ParserStackPeak(void *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607852)

<a id="sym-604604"></a>

## sqlite3AutoLoadExtensions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21660 · prototype

```
SQLITE_PRIVATE void sqlite3AutoLoadExtensions(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607342)

<a id="sym-604605"></a>

## sqlite3CloseExtensions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21662 · prototype

```
SQLITE_PRIVATE void sqlite3CloseExtensions(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607337)

<a id="sym-604606"></a>

## sqlite3TableLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21668 · prototype

```
SQLITE_PRIVATE void sqlite3TableLock(Parse *,int,Pgno,u8,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607050)

<a id="sym-604607"></a>

## sqlite3Utf8To8

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21674 · prototype

```
SQLITE_PRIVATE int sqlite3Utf8To8(unsigned char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605164)

<a id="sym-604608"></a>

## sqlite3VtabClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21690 · prototype

```
SQLITE_PRIVATE void sqlite3VtabClear(sqlite3 * db,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607567)

<a id="sym-604609"></a>

## sqlite3VtabDisconnect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21691 · prototype

```
SQLITE_PRIVATE void sqlite3VtabDisconnect(sqlite3 * db,Table * p)
```

[Разбор связанной реализации](symbols-0608.md#sym-607565)

<a id="sym-604610"></a>

## sqlite3VtabSync

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21692 · prototype

```
SQLITE_PRIVATE int sqlite3VtabSync(sqlite3 * db,Vdbe *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607582)

<a id="sym-604611"></a>

## sqlite3VtabRollback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21693 · prototype

```
SQLITE_PRIVATE int sqlite3VtabRollback(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0608.md#sym-607583)

<a id="sym-604612"></a>

## sqlite3VtabCommit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21694 · prototype

```
SQLITE_PRIVATE int sqlite3VtabCommit(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0608.md#sym-607584)

<a id="sym-604613"></a>

## sqlite3VtabLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21695 · prototype

```
SQLITE_PRIVATE void sqlite3VtabLock(VTable *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607561)

<a id="sym-604614"></a>

## sqlite3VtabUnlock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21696 · prototype

```
SQLITE_PRIVATE void sqlite3VtabUnlock(VTable *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607563)

<a id="sym-604615"></a>

## sqlite3VtabModuleUnref

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21697 · prototype

```
SQLITE_PRIVATE void sqlite3VtabModuleUnref(sqlite3 *,Module *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607560)

<a id="sym-604616"></a>

## sqlite3VtabUnlockList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21698 · prototype

```
SQLITE_PRIVATE void sqlite3VtabUnlockList(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607566)

<a id="sym-604617"></a>

## sqlite3VtabSavepoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21699 · prototype

```
SQLITE_PRIVATE int sqlite3VtabSavepoint(sqlite3 *,int,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607586)

<a id="sym-604618"></a>

## sqlite3VtabImportErrmsg

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21700 · prototype

```
SQLITE_PRIVATE void sqlite3VtabImportErrmsg(Vdbe *,sqlite3_vtab *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606484)

<a id="sym-604619"></a>

## sqlite3GetVTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21701 · prototype

```
SQLITE_PRIVATE VTable * sqlite3GetVTable(sqlite3 *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607562)

<a id="sym-604620"></a>

## sqlite3VtabCreateModule

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21702 · prototype

```
SQLITE_PRIVATE Module * sqlite3VtabCreateModule(sqlite3 *,const char *,const sqlite3_module *,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142586](symbols-0608.md#sym-607371)

<a id="sym-604621"></a>

## sqlite3ReadOnlyShadowTables

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21711 · prototype

```
SQLITE_PRIVATE int sqlite3ReadOnlyShadowTables(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0608.md#sym-607128)

<a id="sym-604622"></a>

## sqlite3ShadowTableName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21713 · prototype

```
SQLITE_PRIVATE int sqlite3ShadowTableName(sqlite3 * db,const char * zName)
```

[Разбор связанной реализации](symbols-0608.md#sym-607115)

<a id="sym-604623"></a>

## sqlite3IsShadowTableOf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21714 · prototype

```
SQLITE_PRIVATE int sqlite3IsShadowTableOf(sqlite3 *,Table *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607113)

<a id="sym-604624"></a>

## sqlite3MarkAllShadowTablesOf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21715 · prototype

```
SQLITE_PRIVATE void sqlite3MarkAllShadowTablesOf(sqlite3 *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607114)

<a id="sym-604625"></a>

## sqlite3VtabEponymousTableInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21721 · prototype

```
SQLITE_PRIVATE int sqlite3VtabEponymousTableInit(Parse *,Module *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607589)

<a id="sym-604626"></a>

## sqlite3VtabEponymousTableClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21722 · prototype

```
SQLITE_PRIVATE void sqlite3VtabEponymousTableClear(sqlite3 *,Module *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607590)

<a id="sym-604627"></a>

## sqlite3VtabMakeWritable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21723 · prototype

```
SQLITE_PRIVATE void sqlite3VtabMakeWritable(Parse *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607588)

<a id="sym-604628"></a>

## sqlite3VtabBeginParse

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21724 · prototype

```
SQLITE_PRIVATE void sqlite3VtabBeginParse(Parse *,Token *,Token *,Token *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607569)

<a id="sym-604629"></a>

## sqlite3VtabFinishParse

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21725 · prototype

```
SQLITE_PRIVATE void sqlite3VtabFinishParse(Parse *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607571)

<a id="sym-604630"></a>

## sqlite3VtabArgInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21726 · prototype

```
SQLITE_PRIVATE void sqlite3VtabArgInit(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607572)

<a id="sym-604631"></a>

## sqlite3VtabArgExtend

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21727 · prototype

```
SQLITE_PRIVATE void sqlite3VtabArgExtend(Parse *,Token *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607573)

<a id="sym-604632"></a>

## sqlite3VtabCallCreate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21728 · prototype

```
SQLITE_PRIVATE int sqlite3VtabCallCreate(sqlite3 *,int,const char *,char **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607578)

<a id="sym-604633"></a>

## sqlite3VtabCallConnect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21729 · prototype

```
SQLITE_PRIVATE int sqlite3VtabCallConnect(Parse *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607575)

<a id="sym-604634"></a>

## sqlite3VtabCallDestroy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21730 · prototype

```
SQLITE_PRIVATE int sqlite3VtabCallDestroy(sqlite3 *,int,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607580)

<a id="sym-604635"></a>

## sqlite3VtabBegin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21731 · prototype

```
SQLITE_PRIVATE int sqlite3VtabBegin(sqlite3 *,VTable *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607585)

<a id="sym-604636"></a>

## sqlite3VtabOverloadFunction

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21733 · prototype

```
SQLITE_PRIVATE FuncDef * sqlite3VtabOverloadFunction(sqlite3 *,FuncDef *,int nArg,Expr *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607587)

<a id="sym-604637"></a>

## sqlite3VtabUsesAllSchemas

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21734 · prototype

```
SQLITE_PRIVATE void sqlite3VtabUsesAllSchemas(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607751)

<a id="sym-604638"></a>

## sqlite3StmtCurrentTime

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21735 · prototype

```
SQLITE_PRIVATE sqlite3_int64 sqlite3StmtCurrentTime(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606546)

<a id="sym-604639"></a>

## sqlite3VdbeParameterIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21736 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeParameterIndex(Vdbe *,const char *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606595)

<a id="sym-604640"></a>

## sqlite3TransferBindings

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21737 · prototype

```
SQLITE_PRIVATE int sqlite3TransferBindings(sqlite3_stmt *,sqlite3_stmt *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606597)

<a id="sym-604641"></a>

## sqlite3ParseObjectInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21738 · prototype

```
SQLITE_PRIVATE void sqlite3ParseObjectInit(Parse *,sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607383)

<a id="sym-604642"></a>

## sqlite3ParseObjectReset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21739 · prototype

```
SQLITE_PRIVATE void sqlite3ParseObjectReset(Parse *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607381)

<a id="sym-604643"></a>

## sqlite3ParserAddCleanup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21740 · prototype

```
SQLITE_PRIVATE void * sqlite3ParserAddCleanup(Parse *,void (*)(sqlite3 *,void *),void *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 110617](symbols-0607.md#sym-606830) · [строка 123410](symbols-0608.md#sym-607091) · [строка 134101](symbols-0608.md#sym-607312) · [строка 146922](symbols-0608.md#sym-607437)

<a id="sym-604644"></a>

## sqlite3Normalize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21742 · prototype

```
SQLITE_PRIVATE char * sqlite3Normalize(Vdbe *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607879)

<a id="sym-604645"></a>

## sqlite3Reprepare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21744 · prototype

```
SQLITE_PRIVATE int sqlite3Reprepare(Vdbe *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607386)

<a id="sym-604646"></a>

## sqlite3ExprListCheckLength

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21745 · prototype

```
SQLITE_PRIVATE void sqlite3ExprListCheckLength(Parse *,ExprList *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606861)

<a id="sym-604647"></a>

## sqlite3ExprCompareCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21746 · prototype

```
SQLITE_PRIVATE CollSeq * sqlite3ExprCompareCollSeq(Parse *,const Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606803)

<a id="sym-604648"></a>

## sqlite3BinaryCompareCollSeq

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21747 · prototype

```
SQLITE_PRIVATE CollSeq * sqlite3BinaryCompareCollSeq(Parse *,const Expr *,const Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606802)

<a id="sym-604649"></a>

## sqlite3TempInMemory

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21748 · prototype

```
SQLITE_PRIVATE int sqlite3TempInMemory(const sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607951)

<a id="sym-604650"></a>

## sqlite3JournalModename

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21749 · prototype

```
SQLITE_PRIVATE const char * sqlite3JournalModename(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607355)

<a id="sym-604651"></a>

## sqlite3Checkpoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21751 · prototype

```
SQLITE_PRIVATE int sqlite3Checkpoint(sqlite3 *,int,int,int *,int *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607950)

<a id="sym-604652"></a>

## sqlite3WalDefaultHook

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21752 · prototype

```
SQLITE_PRIVATE int sqlite3WalDefaultHook(void *,sqlite3 *,const char *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607945)

<a id="sym-604653"></a>

## sqlite3CteNew

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21755 · prototype

```
SQLITE_PRIVATE Cte * sqlite3CteNew(Parse *,Token *,ExprList *,Select *,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607173)

<a id="sym-604654"></a>

## sqlite3CteDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21756 · prototype

```
SQLITE_PRIVATE void sqlite3CteDelete(sqlite3 *,Cte *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607175)

<a id="sym-604655"></a>

## sqlite3WithAdd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21757 · prototype

```
SQLITE_PRIVATE With * sqlite3WithAdd(Parse *,With *,Cte *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607176)

<a id="sym-604656"></a>

## sqlite3WithDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21758 · prototype

```
SQLITE_PRIVATE void sqlite3WithDelete(sqlite3 *,With *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607177)

<a id="sym-604657"></a>

## sqlite3WithDeleteGeneric

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21759 · prototype

```
SQLITE_PRIVATE void sqlite3WithDeleteGeneric(sqlite3 *,void *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607178)

<a id="sym-604658"></a>

## sqlite3WithPush

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21760 · prototype

```
SQLITE_PRIVATE With * sqlite3WithPush(Parse *,With *,u8)
```

[Разбор связанной реализации](symbols-0608.md#sym-607469)

<a id="sym-604659"></a>

## sqlite3UpsertNew

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21769 · prototype

```
SQLITE_PRIVATE Upsert * sqlite3UpsertNew(sqlite3 *,ExprList *,Expr *,ExprList *,Expr *,Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607546)

<a id="sym-604660"></a>

## sqlite3UpsertDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21770 · prototype

```
SQLITE_PRIVATE void sqlite3UpsertDelete(sqlite3 *,Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607544)

<a id="sym-604661"></a>

## sqlite3UpsertDup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21771 · prototype

```
SQLITE_PRIVATE Upsert * sqlite3UpsertDup(sqlite3 *,Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607545)

<a id="sym-604662"></a>

## sqlite3UpsertAnalyzeTarget

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21772 · prototype

```
SQLITE_PRIVATE int sqlite3UpsertAnalyzeTarget(Parse *,SrcList *,Upsert *,Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607547)

<a id="sym-604663"></a>

## sqlite3UpsertDoUpdate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21773 · prototype

```
SQLITE_PRIVATE void sqlite3UpsertDoUpdate(Parse *,Upsert *,Table *,Index *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607550)

<a id="sym-604664"></a>

## sqlite3UpsertOfIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21774 · prototype

```
SQLITE_PRIVATE Upsert * sqlite3UpsertOfIndex(Upsert *,Index *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607549)

<a id="sym-604665"></a>

## sqlite3UpsertNextIsIPK

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21775 · prototype

```
SQLITE_PRIVATE int sqlite3UpsertNextIsIPK(Upsert *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607548)

<a id="sym-604666"></a>

## sqlite3FkCheck

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21793 · prototype

```
SQLITE_PRIVATE void sqlite3FkCheck(Parse *,Table *,int,int,int *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607298)

<a id="sym-604667"></a>

## sqlite3FkDropTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21794 · prototype

```
SQLITE_PRIVATE void sqlite3FkDropTable(Parse *,SrcList *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607294)

<a id="sym-604668"></a>

## sqlite3FkActions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21795 · prototype

```
SQLITE_PRIVATE void sqlite3FkActions(Parse *,Table *,ExprList *,int,int *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607302)

<a id="sym-604669"></a>

## sqlite3FkRequired

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21796 · prototype

```
SQLITE_PRIVATE int sqlite3FkRequired(Parse *,Table *,int *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607300)

<a id="sym-604670"></a>

## sqlite3FkOldmask

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21797 · prototype

```
SQLITE_PRIVATE u32 sqlite3FkOldmask(Parse *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607299)

<a id="sym-604671"></a>

## sqlite3FkReferences

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21798 · prototype

```
SQLITE_PRIVATE FKey * sqlite3FkReferences(Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607291)

<a id="sym-604672"></a>

## sqlite3FkClearTriggerCache

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21799 · prototype

```
SQLITE_PRIVATE void sqlite3FkClearTriggerCache(sqlite3 *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607293)

<a id="sym-604673"></a>

## sqlite3FkDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21810 · prototype

```
SQLITE_PRIVATE void sqlite3FkDelete(sqlite3 *,Table *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607303)

<a id="sym-604674"></a>

## sqlite3FkLocateIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21811 · prototype

```
SQLITE_PRIVATE int sqlite3FkLocateIndex(Parse *,Table *,FKey *,Index **,int **)
```

[Разбор связанной реализации](symbols-0608.md#sym-607286)

<a id="sym-604675"></a>

## sqlite3BeginBenignMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21830 · prototype

```
SQLITE_PRIVATE void sqlite3BeginBenignMalloc(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604886)

<a id="sym-604676"></a>

## sqlite3EndBenignMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21831 · prototype

```
SQLITE_PRIVATE void sqlite3EndBenignMalloc(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604887)

<a id="sym-604677"></a>

## sqlite3FindInIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21851 · prototype

```
SQLITE_PRIVATE int sqlite3FindInIndex(Parse *,Expr *,u32,int *,int *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606891)

<a id="sym-604678"></a>

## sqlite3JournalOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21853 · prototype

```
SQLITE_PRIVATE int sqlite3JournalOpen(sqlite3_vfs *,const char *,sqlite3_file *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606743)

<a id="sym-604679"></a>

## sqlite3JournalSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21854 · prototype

```
SQLITE_PRIVATE int sqlite3JournalSize(sqlite3_vfs *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606747)

<a id="sym-604680"></a>

## sqlite3JournalCreate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21857 · prototype

```
SQLITE_PRIVATE int sqlite3JournalCreate(sqlite3_file *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606745)

<a id="sym-604681"></a>

## sqlite3JournalIsInMemory

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21860 · prototype

```
SQLITE_PRIVATE int sqlite3JournalIsInMemory(sqlite3_file * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606746)

<a id="sym-604682"></a>

## sqlite3MemJournalOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21861 · prototype

```
SQLITE_PRIVATE void sqlite3MemJournalOpen(sqlite3_file *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606744)

<a id="sym-604683"></a>

## sqlite3ExprSetHeightAndFlags

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21863 · prototype

```
SQLITE_PRIVATE void sqlite3ExprSetHeightAndFlags(Parse * pParse,Expr * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 110449](symbols-0607.md#sym-606825) · [строка 110571](symbols-0607.md#sym-606828) · [строка 178460](symbols-0608.md#sym-607860)

<a id="sym-604684"></a>

## sqlite3SelectExprHeight

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21865 · prototype

```
SQLITE_PRIVATE int sqlite3SelectExprHeight(const Select *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606818)

<a id="sym-604685"></a>

## sqlite3ExprCheckHeight

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21866 · prototype

```
SQLITE_PRIVATE int sqlite3ExprCheckHeight(Parse *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606812)

<a id="sym-604686"></a>

## sqlite3ExprSetErrorOffset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21871 · prototype

```
SQLITE_PRIVATE void sqlite3ExprSetErrorOffset(Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606820)

<a id="sym-604687"></a>

## sqlite3Get4byte

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21873 · prototype

```
SQLITE_PRIVATE u32 sqlite3Get4byte(const u8 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605205)

<a id="sym-604688"></a>

## sqlite3Put4byte

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21874 · prototype

```
SQLITE_PRIVATE void sqlite3Put4byte(u8 *,u32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 65986](symbols-0606.md#sym-605927) · [строка 67160](symbols-0606.md#sym-605957) · [строка 69060](symbols-0606.md#sym-605986) · [строка 82426](symbols-0607.md#sym-606246)

<a id="sym-604689"></a>

## sqlite3ConnectionBlocked

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21877 · prototype

```
SQLITE_PRIVATE void sqlite3ConnectionBlocked(sqlite3 *,sqlite3 *)
```

[Разбор связанной реализации](symbols-0609.md#sym-608016)

<a id="sym-604690"></a>

## sqlite3ConnectionUnlocked

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21878 · prototype

```
SQLITE_PRIVATE void sqlite3ConnectionUnlocked(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0609.md#sym-608017)

<a id="sym-604691"></a>

## sqlite3ConnectionClosed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21879 · prototype

```
SQLITE_PRIVATE void sqlite3ConnectionClosed(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0609.md#sym-608018)

<a id="sym-604692"></a>

## sqlite3ParserTrace

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21887 · prototype

```
SQLITE_PRIVATE void sqlite3ParserTrace(FILE *,char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607844)

<a id="sym-604693"></a>

## sqlite3ParserCoverage

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21890 · prototype

```
SQLITE_PRIVATE int sqlite3ParserCoverage(FILE *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607853)

<a id="sym-604694"></a>

## sqlite3VdbeIOTraceSql

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21900 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeIOTraceSql(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606421)

<a id="sym-604695"></a>

## sqlite3MemdebugSetType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21936 · prototype

```
SQLITE_PRIVATE void sqlite3MemdebugSetType(void *,u8)
```

[Разбор связанной реализации](symbols-0605.md#sym-604917)

<a id="sym-604696"></a>

## sqlite3MemdebugHasType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21937 · prototype

```
SQLITE_PRIVATE int sqlite3MemdebugHasType(const void *,u8)
```

[Разбор связанной реализации](symbols-0605.md#sym-604918)

<a id="sym-604697"></a>

## sqlite3MemdebugNoType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21938 · prototype

```
SQLITE_PRIVATE int sqlite3MemdebugNoType(const void *,u8)
```

[Разбор связанной реализации](symbols-0605.md#sym-604919)

<a id="sym-604698"></a>

## sqlite3ThreadCreate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21952 · prototype

```
SQLITE_PRIVATE int sqlite3ThreadCreate(SQLiteThread **,void * (*)(void *),void *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 104281](symbols-0607.md#sym-606677)

<a id="sym-604699"></a>

## sqlite3ThreadJoin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21953 · prototype

```
SQLITE_PRIVATE int sqlite3ThreadJoin(SQLiteThread *,void **)
```

Реализация для этой записи пока не установлена.

<a id="sym-604700"></a>

## sqlite3DbpageRegister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21957 · prototype

```
SQLITE_PRIVATE int sqlite3DbpageRegister(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604701"></a>

## sqlite3DbstatRegister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21960 · prototype

```
SQLITE_PRIVATE int sqlite3DbstatRegister(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604702"></a>

## sqlite3ExprVectorSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21963 · prototype

```
SQLITE_PRIVATE int sqlite3ExprVectorSize(const Expr * pExpr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606806)

<a id="sym-604703"></a>

## sqlite3ExprIsVector

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21964 · prototype

```
SQLITE_PRIVATE int sqlite3ExprIsVector(const Expr * pExpr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606805)

<a id="sym-604704"></a>

## sqlite3VectorFieldSubexpr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21965 · prototype

```
SQLITE_PRIVATE Expr * sqlite3VectorFieldSubexpr(Expr *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606807)

<a id="sym-604705"></a>

## sqlite3ExprForVectorField

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21966 · prototype

```
SQLITE_PRIVATE Expr * sqlite3ExprForVectorField(Parse *,Expr *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606808)

<a id="sym-604706"></a>

## sqlite3VectorErrorMsg

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21967 · prototype

```
SQLITE_PRIVATE void sqlite3VectorErrorMsg(Parse *,Expr *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606894)

<a id="sym-604707"></a>

## sqlite3CompileOptions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21970 · prototype

```
SQLITE_PRIVATE const char ** sqlite3CompileOptions(int * pnOpt)
```

[Разбор связанной реализации](symbols-0605.md#sym-604711)

<a id="sym-604708"></a>

## sqlite3KvvfsInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21974 · prototype

```
SQLITE_PRIVATE int sqlite3KvvfsInit(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605302)

<a id="sym-604709"></a>

## sqlite3Hwtime

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 21980 · prototype

```
SQLITE_PRIVATE sqlite3_uint64 sqlite3Hwtime(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-604710"></a>

## local_ioerr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 22059 · function

```
void local_ioerr()
```

AST · строки 22059–22063

```
22060 Вызывает IOTRACE(("IOERR\n"))
22061 Операция — sqlite3_io_error_hit++
22062 Если ( !sqlite3_io_error_benign )
22062   Операция — sqlite3_io_error_hardhit++
```

<a id="sym-604711"></a>

## sqlite3CompileOptions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 22888 · function

```
SQLITE_PRIVATE const char ** sqlite3CompileOptions(int * pnOpt)
```

AST · строки 22888–22891

```
22889 Записывает в *pnOpt значение sizeof(sqlite3azCompileOpt) / sizeof(sqlite3azCompileOpt[0])
22890 Возвращает (const char**)sqlite3azCompileOpt
```

<a id="sym-604712"></a>

## sqlite3VdbeError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23895 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeError(Vdbe *,const char *,...)
```

[Разбор связанной реализации](symbols-0607.md#sym-606330)

Комментарий исходника

```
* Function prototypes
```

<a id="sym-604713"></a>

## sqlite3VdbeFreeCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23896 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeFreeCursor(Vdbe *,VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606425)

<a id="sym-604714"></a>

## sqlite3VdbeFreeCursorNN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23897 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeFreeCursorNN(Vdbe *,VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606427)

<a id="sym-604715"></a>

## sqliteVdbePopStack

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23898 · prototype

```
void sqliteVdbePopStack(Vdbe *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-604716"></a>

## sqlite3VdbeHandleMovedCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23899 · prototype

```
SQLITE_PRIVATE int SQLITE_NOINLINE sqlite3VdbeHandleMovedCursor(VdbeCursor * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606448)

<a id="sym-604717"></a>

## sqlite3VdbeFinishMoveto

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23900 · prototype

```
SQLITE_PRIVATE int SQLITE_NOINLINE sqlite3VdbeFinishMoveto(VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606447)

<a id="sym-604718"></a>

## sqlite3VdbeCursorRestore

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23901 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeCursorRestore(VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606449)

<a id="sym-604719"></a>

## sqlite3VdbeSerialTypeLen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23902 · prototype

```
SQLITE_PRIVATE u32 sqlite3VdbeSerialTypeLen(u32)
```

[Разбор связанной реализации](symbols-0607.md#sym-606450)

<a id="sym-604720"></a>

## sqlite3VdbeOneByteSerialTypeLen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23903 · prototype

```
SQLITE_PRIVATE u8 sqlite3VdbeOneByteSerialTypeLen(u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606451)

<a id="sym-604721"></a>

## sqlite3FloatSwap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23905 · prototype

```
SQLITE_PRIVATE u64 sqlite3FloatSwap(u64 in)
```

[Разбор связанной реализации](symbols-0607.md#sym-606452)

<a id="sym-604722"></a>

## sqlite3VdbeSerialGet

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23910 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSerialGet(const unsigned char *,u32,Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606455)

<a id="sym-604723"></a>

## sqlite3VdbeDeleteAuxData

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23911 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeDeleteAuxData(sqlite3 *,AuxData **,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606444)

<a id="sym-604724"></a>

## sqlite2BtreeKeyCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23913 · prototype

```
int sqlite2BtreeKeyCompare(BtCursor *,const void *,int,int,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-604725"></a>

## sqlite3VdbeIdxKeyCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23914 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeIdxKeyCompare(sqlite3 *,VdbeCursor *,UnpackedRecord *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606474)

<a id="sym-604726"></a>

## sqlite3VdbeIdxRowid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23915 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeIdxRowid(sqlite3 *,BtCursor *,i64 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606473)

<a id="sym-604727"></a>

## sqlite3VdbeExec

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23916 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeExec(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606647)

<a id="sym-604728"></a>

## sqlite3VdbeNextOpcode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23918 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeNextOpcode(Vdbe *,Mem *,int,int *,int *,Op **)
```

[Разбор связанной реализации](symbols-0607.md#sym-606417)

<a id="sym-604729"></a>

## sqlite3VdbeDisplayP4

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23919 · prototype

```
SQLITE_PRIVATE char * sqlite3VdbeDisplayP4(sqlite3 *,Op *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606407)

<a id="sym-604730"></a>

## sqlite3VdbeDisplayComment

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23922 · prototype

```
SQLITE_PRIVATE char * sqlite3VdbeDisplayComment(sqlite3 *,const Op *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606405)

<a id="sym-604731"></a>

## sqlite3VdbeList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23925 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeList(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606419)

<a id="sym-604732"></a>

## sqlite3VdbeHalt

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23927 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeHalt(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606438)

<a id="sym-604733"></a>

## sqlite3VdbeChangeEncoding

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23928 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeChangeEncoding(Mem *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606260)

<a id="sym-604734"></a>

## sqlite3VdbeMemTooBig

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23929 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemTooBig(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606300)

<a id="sym-604735"></a>

## sqlite3VdbeMemCopy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23930 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemCopy(Mem *,const Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606304)

<a id="sym-604736"></a>

## sqlite3VdbeMemShallowCopy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23931 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemShallowCopy(Mem *,const Mem *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606303)

<a id="sym-604737"></a>

## sqlite3VdbeMemMove

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23932 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemMove(Mem *,Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606305)

<a id="sym-604738"></a>

## sqlite3VdbeMemNulTerminate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23933 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemNulTerminate(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606267)

<a id="sym-604739"></a>

## sqlite3VdbeMemSetStr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23934 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemSetStr(Mem *,const char *,i64,u8,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35091](symbols-0606.md#sym-605165) · [строка 84656](symbols-0607.md#sym-606315) · [строка 84939](symbols-0607.md#sym-606322) · [строка 87429](symbols-0607.md#sym-606419)

<a id="sym-604740"></a>

## sqlite3VdbeMemSetInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23935 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemSetInt64(Mem *,i64)
```

[Разбор связанной реализации](symbols-0607.md#sym-606293)

<a id="sym-604741"></a>

## sqlite3VdbeMemSetDouble

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23939 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemSetDouble(Mem *,double)
```

[Разбор связанной реализации](symbols-0607.md#sym-606297)

<a id="sym-604742"></a>

## sqlite3VdbeMemSetPointer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23941 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemSetPointer(Mem *,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 91065](symbols-0607.md#sym-606522) · [строка 92314](symbols-0607.md#sym-606586) · [строка 101700](symbols-0607.md#sym-606647)

<a id="sym-604743"></a>

## sqlite3VdbeMemInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23942 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemInit(Mem *,sqlite3 *,u16)
```

[Разбор связанной реализации](symbols-0607.md#sym-606287)

<a id="sym-604744"></a>

## sqlite3VdbeMemSetNull

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23943 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemSetNull(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606288)

<a id="sym-604745"></a>

## sqlite3VdbeMemSetZeroBlob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23945 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemSetZeroBlob(Mem *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606290)

<a id="sym-604746"></a>

## sqlite3VdbeMemSetZeroBlob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23947 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemSetZeroBlob(Mem *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606291)

<a id="sym-604747"></a>

## sqlite3VdbeMemIsRowSet

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23950 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemIsRowSet(const Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606298)

<a id="sym-604748"></a>

## sqlite3VdbeMemSetRowSet

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23952 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemSetRowSet(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606299)

<a id="sym-604749"></a>

## sqlite3VdbeMemZeroTerminateIfAble

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23953 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemZeroTerminateIfAble(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606263)

<a id="sym-604750"></a>

## sqlite3VdbeMemMakeWriteable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23954 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemMakeWriteable(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606265)

<a id="sym-604751"></a>

## sqlite3VdbeMemStringify

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23955 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemStringify(Mem *,u8,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606268)

<a id="sym-604752"></a>

## sqlite3IntFloatCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23956 · prototype

```
SQLITE_PRIVATE int sqlite3IntFloatCompare(i64,double)
```

[Разбор связанной реализации](symbols-0607.md#sym-606465)

<a id="sym-604753"></a>

## sqlite3VdbeIntValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23957 · prototype

```
SQLITE_PRIVATE i64 sqlite3VdbeIntValue(const Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606276)

<a id="sym-604754"></a>

## sqlite3VdbeMemIntegerify

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23958 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemIntegerify(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606281)

<a id="sym-604755"></a>

## sqlite3VdbeRealValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23959 · prototype

```
SQLITE_PRIVATE double sqlite3VdbeRealValue(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606278)

<a id="sym-604756"></a>

## sqlite3VdbeBooleanValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23960 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeBooleanValue(Mem *,int ifNull)
```

[Разбор связанной реализации](symbols-0607.md#sym-606279)

<a id="sym-604757"></a>

## sqlite3VdbeIntegerAffinity

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23961 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeIntegerAffinity(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606280)

<a id="sym-604758"></a>

## sqlite3VdbeMemRealify

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23962 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemRealify(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606282)

<a id="sym-604759"></a>

## sqlite3VdbeMemNumerify

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23963 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemNumerify(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606285)

<a id="sym-604760"></a>

## sqlite3VdbeMemCast

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23964 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemCast(Mem *,u8,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606286)

<a id="sym-604761"></a>

## sqlite3VdbeMemFromBtree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23965 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemFromBtree(BtCursor *,u32,u32,Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606307)

<a id="sym-604762"></a>

## sqlite3VdbeMemFromBtreeZeroOffset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23966 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemFromBtreeZeroOffset(BtCursor *,u32,Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606308)

<a id="sym-604763"></a>

## sqlite3VdbeMemRelease

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23967 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemRelease(Mem * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606273)

<a id="sym-604764"></a>

## sqlite3VdbeMemReleaseMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23968 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemReleaseMalloc(Mem * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606274)

<a id="sym-604765"></a>

## sqlite3VdbeMemFinalize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23969 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemFinalize(Mem *,FuncDef *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606269)

<a id="sym-604766"></a>

## sqlite3VdbeMemAggValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23971 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemAggValue(Mem *,Mem *,FuncDef *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606270)

<a id="sym-604767"></a>

## sqlite3OpcodeName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23974 · prototype

```
SQLITE_PRIVATE const char * sqlite3OpcodeName(int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605233)

<a id="sym-604768"></a>

## sqlite3VdbeMemGrow

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23976 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemGrow(Mem * pMem,int n,int preserve)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83233](symbols-0607.md#sym-606262)

<a id="sym-604769"></a>

## sqlite3VdbeMemClearAndResize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23977 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemClearAndResize(Mem * pMem,int n)
```

[Разбор связанной реализации](symbols-0607.md#sym-606262)

<a id="sym-604770"></a>

## sqlite3VdbeCloseStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23978 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeCloseStatement(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606436)

<a id="sym-604771"></a>

## sqlite3VdbeFrameIsValid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23980 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeFrameIsValid(VdbeFrame *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606415)

<a id="sym-604772"></a>

## sqlite3VdbeFrameMemDel

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23982 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeFrameMemDel(void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606416)

<a id="sym-604773"></a>

## sqlite3VdbeFrameDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23983 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeFrameDelete(VdbeFrame *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606418)

<a id="sym-604774"></a>

## sqlite3VdbeFrameRestore

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23984 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeFrameRestore(VdbeFrame *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606429)

<a id="sym-604775"></a>

## sqlite3VdbePreUpdateHook

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23986 · prototype

```
SQLITE_PRIVATE void sqlite3VdbePreUpdateHook(Vdbe *,VdbeCursor *,int,const char *,Table *,i64,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606486)

<a id="sym-604776"></a>

## sqlite3VdbeTransferError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23989 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeTransferError(Vdbe * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606440)

<a id="sym-604777"></a>

## sqlite3VdbeSorterInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23991 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeSorterInit(sqlite3 *,int,VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606669)

<a id="sym-604778"></a>

## sqlite3VdbeSorterReset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23992 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSorterReset(sqlite3 *,VdbeSorter *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606682)

<a id="sym-604779"></a>

## sqlite3VdbeSorterClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23993 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSorterClose(sqlite3 *,VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606683)

<a id="sym-604780"></a>

## sqlite3VdbeSorterRowkey

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23994 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeSorterRowkey(const VdbeCursor *,Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606719)

<a id="sym-604781"></a>

## sqlite3VdbeSorterNext

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23995 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeSorterNext(sqlite3 *,const VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606717)

<a id="sym-604782"></a>

## sqlite3VdbeSorterRewind

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23996 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeSorterRewind(const VdbeCursor *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606716)

<a id="sym-604783"></a>

## sqlite3VdbeSorterWrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23997 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeSorterWrite(const VdbeCursor *,Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606698)

<a id="sym-604784"></a>

## sqlite3VdbeSorterCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 23998 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeSorterCompare(const VdbeCursor *,Mem *,int,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606720)

<a id="sym-604785"></a>

## sqlite3VdbeValueListFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24000 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeValueListFree(void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606542)

<a id="sym-604786"></a>

## sqlite3VdbeIncrWriteCounter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24003 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeIncrWriteCounter(Vdbe *,VdbeCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606363)

<a id="sym-604787"></a>

## sqlite3VdbeAssertAbortable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24004 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeAssertAbortable(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606364)

<a id="sym-604788"></a>

## sqlite3VdbeEnter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24011 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeEnter(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606409)

<a id="sym-604789"></a>

## sqlite3VdbeLeave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24017 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeLeave(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606411)

<a id="sym-604790"></a>

## sqlite3VdbeMemAboutToChange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24023 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemAboutToChange(Vdbe *,Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606301)

<a id="sym-604791"></a>

## sqlite3VdbeCheckMemInvariants

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24024 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeCheckMemInvariants(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606257)

<a id="sym-604792"></a>

## sqlite3VdbeCheckFk

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24028 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeCheckFk(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606437)

<a id="sym-604793"></a>

## sqlite3VdbePrintSql

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24034 · prototype

```
SQLITE_PRIVATE void sqlite3VdbePrintSql(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606420)

<a id="sym-604794"></a>

## sqlite3VdbeMemPrettyPrint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24035 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMemPrettyPrint(Mem * pMem,StrAccum * pStr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606636)

<a id="sym-604795"></a>

## sqlite3VdbeMemTranslate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24038 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemTranslate(Mem *,u8)
```

Реализация для этой записи пока не установлена.

<a id="sym-604796"></a>

## sqlite3VdbeMemHandleBom

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24039 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemHandleBom(Mem * pMem)
```

[Разбор связанной реализации](symbols-0606.md#sym-605162)

<a id="sym-604797"></a>

## sqlite3VdbeMemExpandBlob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24043 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMemExpandBlob(Mem *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606266)

<a id="sym-604798"></a>

## sqlite3StatusValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24105 · function

```
SQLITE_PRIVATE sqlite3_int64 sqlite3StatusValue(int op)
```

AST · строки 24105–24112

```
24106 Операция — wsdStatInit
24107 Вызывает assert( op>=0 && op<ArraySize(wsdStat.nowValue) )
24108 Вызывает assert( op>=0 && op<ArraySize(statMutex) )
24109 Вызывает assert( sqlite3_mutex_held(statMutex[op] ? sqlite3Pcache1Mutex() : sqlite3MallocMutex()) )
24111 Возвращает wsdStat.nowValue[op]
```

<a id="sym-604799"></a>

## sqlite3StatusUp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24125 · function

```
SQLITE_PRIVATE void sqlite3StatusUp(int op,int N)
```

AST · строки 24125–24135

```
24126 Операция — wsdStatInit
24127 Вызывает assert( op>=0 && op<ArraySize(wsdStat.nowValue) )
24128 Вызывает assert( op>=0 && op<ArraySize(statMutex) )
24129 Вызывает assert( sqlite3_mutex_held(statMutex[op] ? sqlite3Pcache1Mutex() : sqlite3MallocMutex()) )
24131 Обновляет wsdStat.nowValue[op] операцией += с N
24132 Если ( wsdStat.nowValue[op]>wsdStat.mxValue[op] )
24133   Записывает в wsdStat.mxValue[op] значение wsdStat.nowValue[op]
```

<a id="sym-604800"></a>

## sqlite3StatusDown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24136 · function

```
SQLITE_PRIVATE void sqlite3StatusDown(int op,int N)
```

AST · строки 24136–24144

```
24137 Операция — wsdStatInit
24138 Вызывает assert( N>=0 )
24139 Вызывает assert( op>=0 && op<ArraySize(statMutex) )
24140 Вызывает assert( sqlite3_mutex_held(statMutex[op] ? sqlite3Pcache1Mutex() : sqlite3MallocMutex()) )
24142 Вызывает assert( op>=0 && op<ArraySize(wsdStat.nowValue) )
24143 Обновляет wsdStat.nowValue[op] операцией -= с N
```

<a id="sym-604801"></a>

## sqlite3StatusHighwater

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24150 · function

```
SQLITE_PRIVATE void sqlite3StatusHighwater(int op,int X)
```

AST · строки 24150–24165

```
24151 Объявляет — sqlite3StatValueType newValue;
24152 Операция — wsdStatInit
24153 Вызывает assert( X>=0 )
24154 Записывает в newValue значение (sqlite3StatValueType)X
24155 Вызывает assert( op>=0 && op<ArraySize(wsdStat.nowValue) )
24156 Вызывает assert( op>=0 && op<ArraySize(statMutex) )
24157 Вызывает assert( sqlite3_mutex_held(statMutex[op] ? sqlite3Pcache1Mutex() : sqlite3MallocMutex()) )
24159 Вызывает assert( op==SQLITE_STATUS_MALLOC_SIZE || op==SQLITE_STATUS_PAGECACHE_SIZE || op==SQLITE_STATUS_PARSER_STACK )
24162 Если ( newValue>wsdStat.mxValue[op] )
24163   Записывает в wsdStat.mxValue[op] значение newValue
```

<a id="sym-604802"></a>

## sqlite3_status64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24170 · function

```
SQLITE_API int sqlite3_status64(int op,sqlite3_int64 * pCurrent,sqlite3_int64 * pHighwater,int resetFlag)
```

AST · строки 24170–24194

```
24176 Объявляет — sqlite3_mutex *pMutex;
24177 Операция — wsdStatInit
24178 Если ( op<0 || op>=ArraySize(wsdStat.nowValue) )
24179   Возвращает SQLITE_MISUSE_BKPT
24181 Ветка препроцессора — #ifdef SQLITE_ENABLE_API_ARMOR
24182   Если ( pCurrent==0 || pHighwater==0 )
24182     Возвращает SQLITE_MISUSE_BKPT
24184 Записывает в pMutex значение statMutex[op] ? sqlite3Pcache1Mutex() : sqlite3MallocMutex()
24185 Вызывает sqlite3_mutex_enter(pMutex)
24186 Записывает в *pCurrent значение wsdStat.nowValue[op]
24187 Записывает в *pHighwater значение wsdStat.mxValue[op]
24188 Если ( resetFlag )
24189   Записывает в wsdStat.mxValue[op] значение wsdStat.nowValue[op]
24191 Вызывает sqlite3_mutex_leave(pMutex)
24192 Операция — (void)pMutex
24193 Возвращает SQLITE_OK
```

<a id="sym-604803"></a>

## sqlite3_status

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24195 · function

```
SQLITE_API int sqlite3_status(int op,int * pCurrent,int * pHighwater,int resetFlag)
```

AST · строки 24195–24207

```
24196 Объявляет — sqlite3_int64 iCur = 0, iHwtr = 0;
24197 Объявляет — int rc;
24198 Ветка препроцессора — #ifdef SQLITE_ENABLE_API_ARMOR
24199   Если ( pCurrent==0 || pHighwater==0 )
24199     Возвращает SQLITE_MISUSE_BKPT
24201 Записывает в rc значение sqlite3_status64(op, &iCur, &iHwtr, resetFlag)
24202 Если ( rc==0 )
24203   Записывает в *pCurrent значение (int)iCur
24204   Записывает в *pHighwater значение (int)iHwtr
24206 Возвращает rc
```

<a id="sym-604804"></a>

## countLookasideSlots

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24212 · function

```
u32 countLookasideSlots(LookasideSlot * p)
```

AST · строки 24212–24219

```
24213 Объявляет — u32 cnt = 0;
24214 Цикл с условием — while( p )
24215   Записывает в p значение p->pNext
24216   Операция — cnt++
24218 Возвращает cnt
```

<a id="sym-604805"></a>

## sqlite3LookasideUsed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24224 · function

```
SQLITE_PRIVATE int sqlite3LookasideUsed(sqlite3 * db,int * pHighwater)
```

AST · строки 24224–24233

```
24225 Объявляет — u32 nInit = countLookasideSlots(db->lookaside.pInit);
24226 Объявляет — u32 nFree = countLookasideSlots(db->lookaside.pFree);
24227 Ветка препроцессора — #ifndef SQLITE_OMIT_TWOSIZE_LOOKASIDE
24228   Обновляет nInit операцией += с countLookasideSlots(db->lookaside.pSmallInit)
24229   Обновляет nFree операцией += с countLookasideSlots(db->lookaside.pSmallFree)
24231 Если ( pHighwater )
24231   Записывает в *pHighwater значение db->lookaside.nSlot - nInit
24232 Возвращает db->lookaside.nSlot - (nInit+nFree)
```

<a id="sym-604806"></a>

## sqlite3_db_status

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24238 · function

```
SQLITE_API int sqlite3_db_status(sqlite3 * db,int op,int * pCurrent,int * pHighwater,int resetFlag)
```

AST с фрагментами · строки 24238–24434

```
24245 Объявляет — int rc = SQLITE_OK;
24246 Ветка препроцессора — #ifdef SQLITE_ENABLE_API_ARMOR
24247   Если ( !sqlite3SafetyCheckOk(db) || pCurrent==0|| pHighwater==0 )
24248     Возвращает SQLITE_MISUSE_BKPT
24251 Вызывает sqlite3_mutex_enter(db->mutex)
24252 Выбор ветви — switch( op )
24253   Ветка SQLITE_DBSTATUS_LOOKASIDE_USED
24254     Записывает в *pCurrent значение sqlite3LookasideUsed(db, pHighwater)
24255     Если ( resetFlag )
24256       Объявляет — LookasideSlot *p = db->lookaside.pFree;
24257       Если ( p )
24258         Цикл с условием — while( p->pNext )
24258           Записывает в p значение p->pNext
24259         Записывает в p->pNext значение db->lookaside.pInit
24260         Записывает в db->lookaside.pInit значение db->lookaside.pFree
24261         Записывает в db->lookaside.pFree значение 0
24263       Ветка препроцессора — #ifndef SQLITE_OMIT_TWOSIZE_LOOKASIDE
24264         Записывает в p значение db->lookaside.pSmallFree
24265         Если ( p )
24266           Цикл с условием — while( p->pNext )
24266             Записывает в p значение p->pNext
24267           Записывает в p->pNext значение db->lookaside.pSmallInit
24268           Записывает в db->lookaside.pSmallInit значение db->lookaside.pSmallFree
24269           Записывает в db->lookaside.pSmallFree значение 0
24273     Выходит из ближайшего цикла или switch — break;
24276   Ветка SQLITE_DBSTATUS_LOOKASIDE_HIT
24277   Ветка SQLITE_DBSTATUS_LOOKASIDE_MISS_SIZE
24278   Ветка SQLITE_DBSTATUS_LOOKASIDE_MISS_FULL
24279     Вызывает testcase( op==SQLITE_DBSTATUS_LOOKASIDE_HIT )
24280     Вызывает testcase( op==SQLITE_DBSTATUS_LOOKASIDE_MISS_SIZE )
24281     Вызывает testcase( op==SQLITE_DBSTATUS_LOOKASIDE_MISS_FULL )
24282     Вызывает assert( (op-SQLITE_DBSTATUS_LOOKASIDE_HIT)>=0 )
24283     Вызывает assert( (op-SQLITE_DBSTATUS_LOOKASIDE_HIT)<3 )
24284     Записывает в *pCurrent значение 0
24285     Записывает в *pHighwater значение db->lookaside.anStat[op - SQLITE_DBSTATUS_LOOKASIDE_HIT]
24286     Если ( resetFlag )
24287       Записывает в db->lookaside.anStat[op - SQLITE_DBSTATUS_LOOKASIDE_HIT] значение 0
24289     Выходит из ближайшего цикла или switch — break;
24297   Ветка SQLITE_DBSTATUS_CACHE_USED_SHARED
24298   Ветка SQLITE_DBSTATUS_CACHE_USED
24299     Объявляет — int totalUsed = 0;
24300     Объявляет — int i;
24301     Вызывает sqlite3BtreeEnterAll(db)
24302     Цикл — for(i=0; i<db->nDb; i++)
24303       Объявляет — Btree *pBt = db->aDb[i].pBt;
24304       Если ( pBt )
24305         Объявляет — Pager *pPager = sqlite3BtreePager(pBt);
24306         Объявляет — int nByte = sqlite3PagerMemUsed(pPager);
24307         Если ( op==SQLITE_DBSTATUS_CACHE_USED_SHARED )
24308           Записывает в nByte значение nByte / sqlite3BtreeConnectionCount(pBt)
24310         Обновляет totalUsed операцией += с nByte
24313     Вызывает sqlite3BtreeLeaveAll(db)
24314     Записывает в *pCurrent значение totalUsed
24315     Записывает в *pHighwater значение 0
24316     Выходит из ближайшего цикла или switch — break;
24324   Ветка SQLITE_DBSTATUS_SCHEMA_USED
24325     Объявляет — int i;
24326     Объявляет — int nByte = 0;
24328     Вызывает sqlite3BtreeEnterAll(db)
24329     Записывает в db->pnBytesFreed значение &nByte
24330     Вызывает assert( db->lookaside.pEnd==db->lookaside.pTrueEnd )
24331     Записывает в db->lookaside.pEnd значение db->lookaside.pStart
24332     Цикл — for(i=0; i<db->nDb; i++)
24333       Объявляет — Schema *pSchema = db->aDb[i].pSchema;
24334       Если ( ALWAYS(pSchema!=0) )
24335         Объявляет — HashElem *p;
24337         Обновляет nByte операцией += с sqlite3GlobalConfig.m.xRoundup(sizeof(HashElem)) * ( pSchema->tblHash.count + pSchema->trigHash.count + pSchema->idxHash.count + pSchema->fkeyHash.count )
24343         Обновляет nByte операцией += с sqlite3_msize(pSchema->tblHash.ht)
24344         Обновляет nByte операцией += с sqlite3_msize(pSchema->trigHash.ht)
24345         Обновляет nByte операцией += с sqlite3_msize(pSchema->idxHash.ht)
24346         Обновляет nByte операцией += с sqlite3_msize(pSchema->fkeyHash.ht)
24348         Цикл — for(p=sqliteHashFirst(&pSchema->trigHash); p; p=sqliteHashNext(p))
24349           Вызывает sqlite3DeleteTrigger(db, (Trigger*)sqliteHashData(p))
24351         Цикл — for(p=sqliteHashFirst(&pSchema->tblHash); p; p=sqliteHashNext(p))
24352           Вызывает sqlite3DeleteTable(db, (Table *)sqliteHashData(p))
24356     Записывает в db->pnBytesFreed значение 0
24357     Записывает в db->lookaside.pEnd значение db->lookaside.pTrueEnd
24358     Вызывает sqlite3BtreeLeaveAll(db)
24360     Записывает в *pHighwater значение 0
24361     Записывает в *pCurrent значение nByte
24362     Выходит из ближайшего цикла или switch — break;
24370   Ветка SQLITE_DBSTATUS_STMT_USED
24371     Объявляет — struct Vdbe *pVdbe;
24372     Объявляет — int nByte = 0;
24374     Записывает в db->pnBytesFreed значение &nByte
24375     Вызывает assert( db->lookaside.pEnd==db->lookaside.pTrueEnd )
24376     Записывает в db->lookaside.pEnd значение db->lookaside.pStart
24377     Цикл — for(pVdbe=db->pVdbe; pVdbe; pVdbe=pVdbe->pVNext)
24378       Вызывает sqlite3VdbeDelete(pVdbe)
24380     Записывает в db->lookaside.pEnd значение db->lookaside.pTrueEnd
24381     Записывает в db->pnBytesFreed значение 0
24383     Записывает в *pHighwater значение 0
24384     Записывает в *pCurrent значение nByte
24386     Выходит из ближайшего цикла или switch — break;
24394   Ветка SQLITE_DBSTATUS_CACHE_SPILL
24395     Записывает в op значение SQLITE_DBSTATUS_CACHE_WRITE+1
24396   Фрагмент с неоднозначным синтаксисом — deliberate_fall_through case SQLITE_DBSTATUS_CACHE_HIT:
24398   Ветка SQLITE_DBSTATUS_CACHE_MISS
24399   Ветка SQLITE_DBSTATUS_CACHE_WRITE
24400     Объявляет — int i;
24401     Объявляет — u64 nRet = 0;
24402     Вызывает assert( SQLITE_DBSTATUS_CACHE_MISS==SQLITE_DBSTATUS_CACHE_HIT+1 )
24403     Вызывает assert( SQLITE_DBSTATUS_CACHE_WRITE==SQLITE_DBSTATUS_CACHE_HIT+2 )
24405     Цикл — for(i=0; i<db->nDb; i++)
24406       Если ( db->aDb[i].pBt )
24407         Объявляет — Pager *pPager = sqlite3BtreePager(db->aDb[i].pBt);
24408         Вызывает sqlite3PagerCacheStat(pPager, op, resetFlag, &nRet)
24411     Записывает в *pHighwater значение 0
24414     Записывает в *pCurrent значение (int)nRet & 0x7fffffff
24415     Выходит из ближайшего цикла или switch — break;
24422   Ветка SQLITE_DBSTATUS_DEFERRED_FKS
24423     Записывает в *pHighwater значение 0
24424     Записывает в *pCurrent значение db->nDeferredImmCons>0 || db->nDeferredCons>0
24425     Выходит из ближайшего цикла или switch — break;
24428   Ветка default
24429     Записывает в rc значение SQLITE_ERROR
24432 Вызывает sqlite3_mutex_leave(db->mutex)
24433 Возвращает rc
```

<a id="sym-604807"></a>

## localtime

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24497 · prototype

```
struct:tm * __cdecl localtime(const time_t *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605505)

<a id="sym-604808"></a>

## getDigits

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24549 · function

```
int getDigits(const char * zDate,const char * zFormat,...)
```

AST с фрагментами · строки 24549–24585

```
24552 Объявляет — static const u16 aMx[] = { 12, 14, 24, 31, 59, 14712 };
24553 Объявляет — va_list ap;
24554 Объявляет — int cnt = 0;
24555 Объявляет — char nextC;
24556 Вызывает va_start(ap, zFormat)
24557 Тело цикла — do
24558   Объявляет — char N = zFormat[0] - '0';
24559   Объявляет — char min = zFormat[1] - '0';
24560   Объявляет — int val = 0;
24561   Объявляет — u16 max;
24563   Вызывает assert( zFormat[2]>='a' && zFormat[2]<='f' )
24564   Записывает в max значение aMx[zFormat[2] - 'a']
24565   Записывает в nextC значение zFormat[3]
24566   Записывает в val значение 0
24567   Цикл с условием — while( N-- )
24568     Если ( !sqlite3Isdigit(*zDate) )
24569       Переходит к метке — goto end_getDigits;
24571     Записывает в val значение val*10 + *zDate - '0'
24572     Операция — zDate++
24574   Если ( val<(int)min || val>(int)max || (nextC!=0 && nextC!=*zDate) )
24575     Переходит к метке — goto end_getDigits;
24577   Операция — *va_arg(ap,int*) = val
24578   Операция — zDate++
24579   Операция — cnt++
24580   Обновляет zFormat операцией += с 4
24557 Условие продолжения — ( nextC )
24582 Операция — end_getDigits: va_end(ap);
24584 Возвращает cnt
```

<a id="sym-604809"></a>

## parseTimezone

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24603 · function

```
int parseTimezone(const char * zDate,DateTime * p)
```

AST · строки 24603–24631

```
24604 Объявляет — int sgn = 0;
24605 Объявляет — int nHr, nMn;
24606 Объявляет — int c;
24607 Цикл с условием — while( sqlite3Isspace(*zDate) )
24607   Операция — zDate++
24608 Записывает в p->tz значение 0
24609 Записывает в c значение *zDate
24610 Если ( c=='-' )
24611   Записывает в sgn значение -1
24612 Иначе
24612   Если ( c=='+' )
24613     Записывает в sgn значение +1
24614   Иначе
24614     Если ( c=='Z' || c=='z' )
24615       Операция — zDate++
24616       Записывает в p->isLocal значение 0
24617       Записывает в p->isUtc значение 1
24618       Переходит к метке — goto zulu_time;
24619     Иначе
24620       Возвращает c!=0
24622 Операция — zDate++
24623 Если ( getDigits(zDate, "20b:20e", &nHr, &nMn)!=2 )
24624   Возвращает 1
24626 Обновляет zDate операцией += с 5
24627 Записывает в p->tz значение sgn*(nMn + nHr*60)
24628 Операция — zulu_time: while( sqlite3Isspace(*zDate) ){ zDate++; }
24630 Возвращает *zDate!=0
```

<a id="sym-604810"></a>

## parseHhMmSs

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24640 · function

```
int parseHhMmSs(const char * zDate,DateTime * p)
```

AST · строки 24640–24674

```
24641 Объявляет — int h, m, s;
24642 Объявляет — double ms = 0.0;
24643 Если ( getDigits(zDate, "20c:20e", &h, &m)!=2 )
24644   Возвращает 1
24646 Обновляет zDate операцией += с 5
24647 Если ( *zDate==':' )
24648   Операция — zDate++
24649   Если ( getDigits(zDate, "20e", &s)!=1 )
24650     Возвращает 1
24652   Обновляет zDate операцией += с 2
24653   Если ( *zDate=='.' && sqlite3Isdigit(zDate[1]) )
24654     Объявляет — double rScale = 1.0;
24655     Операция — zDate++
24656     Цикл с условием — while( sqlite3Isdigit(*zDate) )
24657       Записывает в ms значение ms*10.0 + *zDate - '0'
24658       Обновляет rScale операцией *= с 10.0
24659       Операция — zDate++
24661     Обновляет ms операцией /= с rScale
24663 Иначе
24664   Записывает в s значение 0
24666 Записывает в p->validJD значение 0
24667 Записывает в p->rawS значение 0
24668 Записывает в p->validHMS значение 1
24669 Записывает в p->h значение h
24670 Записывает в p->m значение m
24671 Записывает в p->s значение s + ms
24672 Если ( parseTimezone(zDate, p) )
24672   Возвращает 1
24673 Возвращает 0
```

<a id="sym-604811"></a>

## datetimeError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24679 · function

```
void datetimeError(DateTime * p)
```

AST · строки 24679–24682

```
24680 Вызывает memset(p, 0, sizeof(*p))
24681 Записывает в p->isError значение 1
```

<a id="sym-604812"></a>

## computeJD

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24690 · function

```
void computeJD(DateTime * p)
```

AST · строки 24690–24728

```
24691 Объявляет — int Y, M, D, A, B, X1, X2;
24693 Если ( p->validJD )
24693   Завершает вызов без значения
24694 Если ( p->validYMD )
24695   Записывает в Y значение p->Y
24696   Записывает в M значение p->M
24697   Записывает в D значение p->D
24698 Иначе
24699   Записывает в Y значение 2000
24700   Записывает в M значение 1
24701   Записывает в D значение 1
24703 Если ( Y<-4713 || Y>9999 || p->rawS )
24704   Вызывает datetimeError(p)
24705   Завершает вызов без значения
24707 Если ( M<=2 )
24708   Операция — Y--
24709   Обновляет M операцией += с 12
24711 Записывает в A значение (Y+4800)/100
24712 Записывает в B значение 38 - A + (A/4)
24713 Записывает в X1 значение 36525*(Y+4716)/100
24714 Записывает в X2 значение 306001*(M+1)/10000
24715 Записывает в p->iJD значение (sqlite3_int64)((X1 + X2 + D + B - 1524.5 ) * 86400000)
24716 Записывает в p->validJD значение 1
24717 Если ( p->validHMS )
24718   Обновляет p->iJD операцией += с p->h*3600000 + p->m*60000 + (sqlite3_int64)(p->s*1000 + 0.5)
24719   Если ( p->tz )
24720     Обновляет p->iJD операцией -= с p->tz*60000
24721     Записывает в p->validYMD значение 0
24722     Записывает в p->validHMS значение 0
24723     Записывает в p->tz значение 0
24724     Записывает в p->isUtc значение 1
24725     Записывает в p->isLocal значение 0
```

<a id="sym-604813"></a>

## computeFloor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24736 · function

```
void computeFloor(DateTime * p)
```

AST · строки 24736–24751

```
24737 Вызывает assert( p->validYMD || p->isError )
24738 Вызывает assert( p->D>=0 && p->D<=31 )
24739 Вызывает assert( p->M>=0 && p->M<=12 )
24740 Если ( p->D<=28 )
24741   Записывает в p->nFloor значение 0
24742 Иначе
24742   Если ( (1<<p->M) & 0x15aa )
24743     Записывает в p->nFloor значение 0
24744   Иначе
24744     Если ( p->M!=2 )
24745       Записывает в p->nFloor значение (p->D==31)
24746     Иначе
24746       Если ( p->Y%4!=0 || (p->Y%100==0 && p->Y%400!=0) )
24747         Записывает в p->nFloor значение p->D - 28
24748       Иначе
24749         Записывает в p->nFloor значение p->D - 29
```

<a id="sym-604814"></a>

## parseYyyyMmDd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24765 · function

```
int parseYyyyMmDd(const char * zDate,DateTime * p)
```

AST · строки 24765–24796

```
24766 Объявляет — int Y, M, D, neg;
24768 Если ( zDate[0]=='-' )
24769   Операция — zDate++
24770   Записывает в neg значение 1
24771 Иначе
24772   Записывает в neg значение 0
24774 Если ( getDigits(zDate, "40f-21a-21d", &Y, &M, &D)!=3 )
24775   Возвращает 1
24777 Обновляет zDate операцией += с 10
24778 Цикл с условием — while( sqlite3Isspace(*zDate) || 'T'==*(u8*)zDate )
24778   Операция — zDate++
24779 Если ( parseHhMmSs(zDate, p)==0 )
24781 Иначе
24781   Если ( *zDate==0 )
24782     Записывает в p->validHMS значение 0
24783   Иначе
24784     Возвращает 1
24786 Записывает в p->validJD значение 0
24787 Записывает в p->validYMD значение 1
24788 Записывает в p->Y значение neg ? -Y : Y
24789 Записывает в p->M значение M
24790 Записывает в p->D значение D
24791 Вызывает computeFloor(p)
24792 Если ( p->tz )
24793   Вызывает computeJD(p)
24795 Возвращает 0
```

<a id="sym-604815"></a>

## clearYMD_HMS_TZ

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24799 · prototype

```
void clearYMD_HMS_TZ(DateTime * p)
```

[Разбор связанной реализации](symbols-0605.md#sym-604823)

<a id="sym-604816"></a>

## setDateTimeToCurrent

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24806 · function

```
int setDateTimeToCurrent(sqlite3_context * context,DateTime * p)
```

AST · строки 24806–24817

```
24807 Записывает в p->iJD значение sqlite3StmtCurrentTime(context)
24808 Если ( p->iJD>0 )
24809   Записывает в p->validJD значение 1
24810   Записывает в p->isUtc значение 1
24811   Записывает в p->isLocal значение 0
24812   Вызывает clearYMD_HMS_TZ(p)
24813   Возвращает 0
24814 Иначе
24815   Возвращает 1
```

<a id="sym-604817"></a>

## setRawDateNumber

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24825 · function

```
void setRawDateNumber(DateTime * p,double r)
```

AST · строки 24825–24832

```
24826 Записывает в p->s значение r
24827 Записывает в p->rawS значение 1
24828 Если ( r>=0.0 && r<5373484.5 )
24829   Записывает в p->iJD значение (sqlite3_int64)(r*86400000.0 + 0.5)
24830   Записывает в p->validJD значение 1
```

<a id="sym-604818"></a>

## parseDateOrTime

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24850 · function

```
int parseDateOrTime(sqlite3_context * context,const char * zDate,DateTime * p)
```

AST · строки 24850–24872

```
24855 Объявляет — double r;
24856 Если ( parseYyyyMmDd(zDate,p)==0 )
24857   Возвращает 0
24858 Иначе
24858   Если ( parseHhMmSs(zDate, p)==0 )
24859     Возвращает 0
24860   Иначе
24860     Если ( sqlite3StrICmp(zDate,"now")==0 && sqlite3NotPureFunc(context) )
24861       Возвращает setDateTimeToCurrent(context, p)
24862     Иначе
24862       Если ( sqlite3AtoF(zDate, &r, sqlite3Strlen30(zDate), SQLITE_UTF8)>0 )
24863         Вызывает setRawDateNumber(p, r)
24864         Возвращает 0
24865       Иначе
24865         Если ( (sqlite3StrICmp(zDate,"subsec")==0 || sqlite3StrICmp(zDate,"subsecond")==0) && sqlite3NotPureFunc(context) )
24868           Записывает в p->useSubsec значение 1
24869           Возвращает setDateTimeToCurrent(context, p)
24871 Возвращает 1
```

<a id="sym-604819"></a>

## validJulianDay

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24888 · function

```
int validJulianDay(sqlite3_int64 iJD)
```

AST · строки 24888–24890

```
24889 Возвращает iJD>=0 && iJD<=INT_464269060799999
```

<a id="sym-604820"></a>

## computeYMD

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24895 · function

```
void computeYMD(DateTime * p)
```

AST · строки 24895–24919

```
24896 Объявляет — int Z, alpha, A, B, C, D, E, X1;
24897 Если ( p->validYMD )
24897   Завершает вызов без значения
24898 Если ( !p->validJD )
24899   Записывает в p->Y значение 2000
24900   Записывает в p->M значение 1
24901   Записывает в p->D значение 1
24902 Иначе
24902   Если ( !validJulianDay(p->iJD) )
24903     Вызывает datetimeError(p)
24904     Завершает вызов без значения
24905   Иначе
24906     Записывает в Z значение (int)((p->iJD + 43200000)/86400000)
24907     Записывает в alpha значение (int)((Z + 32044.75)/36524.25) - 52
24908     Записывает в A значение Z + 1 + alpha - ((alpha+100)/4) + 25
24909     Записывает в B значение A + 1524
24910     Записывает в C значение (int)((B - 122.1)/365.25)
24911     Записывает в D значение (36525*(C&32767))/100
24912     Записывает в E значение (int)((B-D)/30.6001)
24913     Записывает в X1 значение (int)(30.6001*E)
24914     Записывает в p->D значение B - D - X1
24915     Записывает в p->M значение E<14 ? E-1 : E-13
24916     Записывает в p->Y значение p->M>2 ? C - 4716 : C - 4715
24918 Записывает в p->validYMD значение 1
```

<a id="sym-604821"></a>

## computeHMS

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24924 · function

```
void computeHMS(DateTime * p)
```

AST · строки 24924–24935

```
24925 Объявляет — int day_ms, day_min;
24926 Если ( p->validHMS )
24926   Завершает вызов без значения
24927 Вызывает computeJD(p)
24928 Записывает в day_ms значение (int)((p->iJD + 43200000) % 86400000)
24929 Записывает в p->s значение (day_ms % 60000)/1000.0
24930 Записывает в day_min значение day_ms/60000
24931 Записывает в p->m значение day_min % 60
24932 Записывает в p->h значение day_min / 60
24933 Записывает в p->rawS значение 0
24934 Записывает в p->validHMS значение 1
```

<a id="sym-604822"></a>

## computeYMD_HMS

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24940 · function

```
void computeYMD_HMS(DateTime * p)
```

AST · строки 24940–24943

```
24941 Вызывает computeYMD(p)
24942 Вызывает computeHMS(p)
```

<a id="sym-604823"></a>

## clearYMD_HMS_TZ

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24948 · function

```
void clearYMD_HMS_TZ(DateTime * p)
```

AST · строки 24948–24952

```
24949 Записывает в p->validYMD значение 0
24950 Записывает в p->validHMS значение 0
24951 Записывает в p->tz значение 0
```

<a id="sym-604824"></a>

## osLocaltime

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 24988 · function

```
int osLocaltime(time_t * t,struct tm * pTm)
```

AST · строки 24988–25030

```
24989 Объявляет — int rc;
24990 Ветка препроцессора — #if !HAVE_LOCALTIME_R && !HAVE_LOCALTIME_S
24991   Объявляет — struct tm *pX;
24992   Ветка препроцессора — #if SQLITE_THREADSAFE>0
24993     Объявляет — sqlite3_mutex *mutex = sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MAIN);
24995   Вызывает sqlite3_mutex_enter(mutex)
24996   Записывает в pX значение localtime(t)
24997   Ветка препроцессора — #ifndef SQLITE_UNTESTABLE
24998     Если ( sqlite3GlobalConfig.bLocaltimeFault )
24999       Если ( sqlite3GlobalConfig.xAltLocaltime!=0 && 0==sqlite3GlobalConfig.xAltLocaltime((const void*)t,(void*)pTm) )
25002         Записывает в pX значение pTm
25003       Иначе
25004         Записывает в pX значение 0
25008   Если ( pX )
25008     Записывает в *pTm значение *pX
25009   Ветка препроцессора — #if SQLITE_THREADSAFE>0
25010     Вызывает sqlite3_mutex_leave(mutex)
25012   Записывает в rc значение pX==0
25013   Ветка препроцессора — #else
25014     Ветка препроцессора — #ifndef SQLITE_UNTESTABLE
25015       Если ( sqlite3GlobalConfig.bLocaltimeFault )
25016         Если ( sqlite3GlobalConfig.xAltLocaltime!=0 )
25017           Возвращает sqlite3GlobalConfig.xAltLocaltime((const void*)t,(void*)pTm)
25018         Иначе
25019           Возвращает 1
25023     Ветка препроцессора — #if HAVE_LOCALTIME_R
25024       Записывает в rc значение localtime_r(t, pTm)==0
25025       Ветка препроцессора — #else
25026         Записывает в rc значение localtime_s(pTm, t)
25029 Возвращает rc
```

<a id="sym-604825"></a>

## toLocaltime

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25038 · function

```
int toLocaltime(DateTime * p,sqlite3_context * pCtx)
```

AST · строки 25038–25086

```
25042 Объявляет — time_t t;
25043 Объявляет — struct tm sLocal;
25044 Объявляет — int iYearDiff;
25047 Вызывает memset(&sLocal, 0, sizeof(sLocal))
25049 Вызывает computeJD(p)
25050 Если ( p->iJD<2108667600*(i64)100000 /* 1970-01-01 */ || p->iJD>2130141456*(i64)100000 /* 2038-01-18 */ )
25058   Объявляет — DateTime x = *p;
25059   Вызывает computeYMD_HMS(&x)
25060   Записывает в iYearDiff значение (2000 + x.Y%4) - x.Y
25061   Обновляет x.Y операцией += с iYearDiff
25062   Записывает в x.validJD значение 0
25063   Вызывает computeJD(&x)
25064   Записывает в t значение (time_t)(x.iJD/1000 - 21086676*(i64)10000)
25065 Иначе
25066   Записывает в iYearDiff значение 0
25067   Записывает в t значение (time_t)(p->iJD/1000 - 21086676*(i64)10000)
25069 Если ( osLocaltime(&t, &sLocal) )
25070   Вызывает sqlite3_result_error(pCtx, "local time unavailable", -1)
25071   Возвращает SQLITE_ERROR
25073 Записывает в p->Y значение sLocal.tm_year + 1900 - iYearDiff
25074 Записывает в p->M значение sLocal.tm_mon + 1
25075 Записывает в p->D значение sLocal.tm_mday
25076 Записывает в p->h значение sLocal.tm_hour
25077 Записывает в p->m значение sLocal.tm_min
25078 Записывает в p->s значение sLocal.tm_sec + (p->iJD%1000)*0.001
25079 Записывает в p->validYMD значение 1
25080 Записывает в p->validHMS значение 1
25081 Записывает в p->validJD значение 0
25082 Записывает в p->rawS значение 0
25083 Записывает в p->tz значение 0
25084 Записывает в p->isError значение 0
25085 Возвращает SQLITE_OK
```

<a id="sym-604826"></a>

## autoAdjustDate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25116 · function

```
void autoAdjustDate(DateTime * p)
```

AST · строки 25116–25128

```
25117 Если ( !p->rawS || p->validJD )
25118   Записывает в p->rawS значение 0
25119 Иначе
25119   Если ( p->s>=-21086676*(i64)10000 /* -4713-11-24 12:00:00 */ && p->s<=(25340230*(i64)10000)+799 /* 9999-12-31 23:59:59 */ )
25122     Объявляет — double r = p->s*1000.0 + 210866760000000.0;
25123     Вызывает clearYMD_HMS_TZ(p)
25124     Записывает в p->iJD значение (sqlite3_int64)(r + 0.5)
25125     Записывает в p->validJD значение 1
25126     Записывает в p->rawS значение 0
```

<a id="sym-604827"></a>

## parseModifier

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25160 · function

```
int parseModifier(sqlite3_context * pCtx,const char * z,int n,DateTime * p,int idx)
```

AST с фрагментами · строки 25160–25520

```
25167 Объявляет — int rc = 1;
25168 Объявляет — double r;
25169 Выбор ветви — switch(sqlite3UpperToLower[(u8)z[0]] )
25170   Ветка 'a'
25177     Если ( sqlite3_stricmp(z, "auto")==0 )
25178       Если ( idx>1 )
25178         Возвращает 1
25179       Вызывает autoAdjustDate(p)
25180       Записывает в rc значение 0
25182     Выходит из ближайшего цикла или switch — break;
25184   Ветка 'c'
25192     Если ( sqlite3_stricmp(z, "ceiling")==0 )
25193       Вызывает computeJD(p)
25194       Вызывает clearYMD_HMS_TZ(p)
25195       Записывает в rc значение 0
25196       Записывает в p->nFloor значение 0
25198     Выходит из ближайшего цикла или switch — break;
25200   Ветка 'f'
25207     Если ( sqlite3_stricmp(z, "floor")==0 )
25208       Вызывает computeJD(p)
25209       Обновляет p->iJD операцией -= с p->nFloor*86400000
25210       Вызывает clearYMD_HMS_TZ(p)
25211       Записывает в rc значение 0
25213     Выходит из ближайшего цикла или switch — break;
25215   Ветка 'j'
25224     Если ( sqlite3_stricmp(z, "julianday")==0 )
25225       Если ( idx>1 )
25225         Возвращает 1
25226       Если ( p->validJD && p->rawS )
25227         Записывает в rc значение 0
25228         Записывает в p->rawS значение 0
25231     Выходит из ближайшего цикла или switch — break;
25233   Ветка препроцессора — #ifndef SQLITE_OMIT_LOCALTIME
25234     Ветка 'l'
25240       Если ( sqlite3_stricmp(z, "localtime")==0 && sqlite3NotPureFunc(pCtx) )
25241         Записывает в rc значение p->isLocal ? SQLITE_OK : toLocaltime(p, pCtx)
25242         Записывает в p->isUtc значение 0
25243         Записывает в p->isLocal значение 1
25245       Выходит из ближайшего цикла или switch — break;
25248   Ветка 'u'
25255     Если ( sqlite3_stricmp(z, "unixepoch")==0 && p->rawS )
25256       Если ( idx>1 )
25256         Возвращает 1
25257       Записывает в r значение p->s*1000.0 + 210866760000000.0
25258       Если ( r>=0.0 && r<464269060800000.0 )
25259         Вызывает clearYMD_HMS_TZ(p)
25260         Записывает в p->iJD значение (sqlite3_int64)(r + 0.5)
25261         Записывает в p->validJD значение 1
25262         Записывает в p->rawS значение 0
25263         Записывает в rc значение 0
25266     Ветка препроцессора — #ifndef SQLITE_OMIT_LOCALTIME
25267       Объявляет — else if( sqlite3_stricmp(z, "utc")==0 && sqlite3NotPureFunc(pCtx) )
25268       Если ( p->isUtc==0 )
25269         Объявляет — i64 iOrigJD;
25270         Объявляет — i64 iGuess;
25271         Объявляет — int cnt = 0;
25272         Объявляет — i64 iErr;
25274         Вызывает computeJD(p)
25275         Записывает в iGuess значение iOrigJD = p->iJD
25276         Записывает в iErr значение 0
25277         Тело цикла — do
25278           Объявляет — DateTime new;
25279           Вызывает memset(&new, 0, sizeof(new))
25280           Обновляет iGuess операцией -= с iErr
25281           Записывает в new.iJD значение iGuess
25282           Записывает в new.validJD значение 1
25283           Записывает в rc значение toLocaltime(&new, pCtx)
25284           Если ( rc )
25284             Возвращает rc
25285           Объявляет — computeJD(&new);
25286           Записывает в iErr значение new.iJD - iOrigJD
25277         Условие продолжения — ( iErr && cnt++<3 )
25288         Вызывает memset(p, 0, sizeof(*p))
25289         Записывает в p->iJD значение iGuess
25290         Записывает в p->validJD значение 1
25291         Записывает в p->isUtc значение 1
25292         Записывает в p->isLocal значение 0
25294       Записывает в rc значение SQLITE_OK
25297     Выходит из ближайшего цикла или switch — break;
25299   Ветка 'w'
25307     Если ( sqlite3_strnicmp(z, "weekday ", 8)==0 && sqlite3AtoF(&z[8], &r, sqlite3Strlen30(&z[8]), SQLITE_UTF8)>0 && r>=0.0 && r<7.0 && (n=(int)r)==r )
25310       Объявляет — sqlite3_int64 Z;
25311       Вызывает computeYMD_HMS(p)
25312       Записывает в p->tz значение 0
25313       Записывает в p->validJD значение 0
25314       Вызывает computeJD(p)
25315       Записывает в Z значение ((p->iJD + 129600000)/86400000) % 7
25316       Если ( Z>n )
25316         Обновляет Z операцией -= с 7
25317       Обновляет p->iJD операцией += с (n - Z)*86400000
25318       Вызывает clearYMD_HMS_TZ(p)
25319       Записывает в rc значение 0
25321     Выходит из ближайшего цикла или switch — break;
25323   Ветка 's'
25336     Если ( sqlite3_strnicmp(z, "start of ", 9)!=0 )
25337       Если ( sqlite3_stricmp(z, "subsec")==0 || sqlite3_stricmp(z, "subsecond")==0 )
25340         Записывает в p->useSubsec значение 1
25341         Записывает в rc значение 0
25343       Выходит из ближайшего цикла или switch — break;
25345     Если ( !p->validJD && !p->validYMD && !p->validHMS )
25345       Выходит из ближайшего цикла или switch — break;
25346     Обновляет z операцией += с 9
25347     Вызывает computeYMD(p)
25348     Записывает в p->validHMS значение 1
25349     Записывает в p->h значение p->m = 0
25350     Записывает в p->s значение 0.0
25351     Записывает в p->rawS значение 0
25352     Записывает в p->tz значение 0
25353     Записывает в p->validJD значение 0
25354     Если ( sqlite3_stricmp(z,"month")==0 )
25355       Записывает в p->D значение 1
25356       Записывает в rc значение 0
25357     Иначе
25357       Если ( sqlite3_stricmp(z,"year")==0 )
25358         Записывает в p->M значение 1
25359         Записывает в p->D значение 1
25360         Записывает в rc значение 0
25361       Иначе
25361         Если ( sqlite3_stricmp(z,"day")==0 )
25362           Записывает в rc значение 0
25364     Выходит из ближайшего цикла или switch — break;
25366   Ветка '+'
25367   Ветка '-'
25368   Ветка '0'
25369   Ветка '1'
25370   Ветка '2'
25371   Ветка '3'
25372   Ветка '4'
25373   Ветка '5'
25374   Ветка '6'
25375   Ветка '7'
25376   Ветка '8'
25377   Ветка '9'
25378     Объявляет — double rRounder;
25379     Объявляет — int i;
25380     Объявляет — int Y,M,D,h,m,x;
25381     Объявляет — const char *z2 = z;
25382     Объявляет — char z0 = z[0];
25383     Цикл — for(n=1; z[n]; n++)
25384       Если ( z[n]==':' )
25384         Выходит из ближайшего цикла или switch — break;
25385       Если ( sqlite3Isspace(z[n]) )
25385         Выходит из ближайшего цикла или switch — break;
25386       Если ( z[n]=='-' )
25387         Если ( n==5 && getDigits(&z[1], "40f", &Y)==1 )
25387           Выходит из ближайшего цикла или switch — break;
25388         Если ( n==6 && getDigits(&z[1], "50f", &Y)==1 )
25388           Выходит из ближайшего цикла или switch — break;
25391     Если ( sqlite3AtoF(z, &r, n, SQLITE_UTF8)<=0 )
25392       Вызывает assert( rc==1 )
25393       Выходит из ближайшего цикла или switch — break;
25395     Если ( z[n]=='-' )
25400       Если ( z0!='+' && z0!='-' )
25400         Выходит из ближайшего цикла или switch — break;
25401       Если ( n==5 )
25402         Если ( getDigits(&z[1], "40f-20a-20d", &Y, &M, &D)!=3 )
25402           Выходит из ближайшего цикла или switch — break;
25403       Иначе
25404         Вызывает assert( n==6 )
25405         Если ( getDigits(&z[1], "50f-20a-20d", &Y, &M, &D)!=3 )
25405           Выходит из ближайшего цикла или switch — break;
25406         Операция — z++
25408       Если ( M>=12 )
25408         Выходит из ближайшего цикла или switch — break;
25409       Если ( D>=31 )
25409         Выходит из ближайшего цикла или switch — break;
25410       Вызывает computeYMD_HMS(p)
25411       Записывает в p->validJD значение 0
25412       Если ( z0=='-' )
25413         Обновляет p->Y операцией -= с Y
25414         Обновляет p->M операцией -= с M
25415         Записывает в D значение -D
25416       Иначе
25417         Обновляет p->Y операцией += с Y
25418         Обновляет p->M операцией += с M
25420       Записывает в x значение p->M>0 ? (p->M-1)/12 : (p->M-12)/12
25421       Обновляет p->Y операцией += с x
25422       Обновляет p->M операцией -= с x*12
25423       Вызывает computeFloor(p)
25424       Вызывает computeJD(p)
25425       Записывает в p->validHMS значение 0
25426       Записывает в p->validYMD значение 0
25427       Обновляет p->iJD операцией += с (i64)D*86400000
25428       Если ( z[11]==0 )
25429         Записывает в rc значение 0
25430         Выходит из ближайшего цикла или switch — break;
25432       Если ( sqlite3Isspace(z[11]) && getDigits(&z[12], "20c:20e", &h, &m)==2 )
25435         Записывает в z2 значение &z[12]
25436         Записывает в n значение 2
25437       Иначе
25438         Выходит из ближайшего цикла или switch — break;
25441     Если ( z2[n]==':' )
25448       Объявляет — DateTime tx;
25449       Объявляет — sqlite3_int64 day;
25450       Если ( !sqlite3Isdigit(*z2) )
25450         Операция — z2++
25451       Вызывает memset(&tx, 0, sizeof(tx))
25452       Если ( parseHhMmSs(z2, &tx) )
25452         Выходит из ближайшего цикла или switch — break;
25453       Вызывает computeJD(&tx)
25454       Обновляет tx.iJD операцией -= с 43200000
25455       Записывает в day значение tx.iJD/86400000
25456       Обновляет tx.iJD операцией -= с day*86400000
25457       Если ( z0=='-' )
25457         Записывает в tx.iJD значение -tx.iJD
25458       Вызывает computeJD(p)
25459       Вызывает clearYMD_HMS_TZ(p)
25460       Обновляет p->iJD операцией += с tx.iJD
25461       Записывает в rc значение 0
25462       Выходит из ближайшего цикла или switch — break;
25467     Обновляет z операцией += с n
25468     Цикл с условием — while( sqlite3Isspace(*z) )
25468       Операция — z++
25469     Записывает в n значение sqlite3Strlen30(z)
25470     Если ( n<3 || n>10 )
25470       Выходит из ближайшего цикла или switch — break;
25471     Если ( sqlite3UpperToLower[(u8)z[n-1]]=='s' )
25471       Операция — n--
25472     Вызывает computeJD(p)
25473     Вызывает assert( rc==1 )
25474     Записывает в rRounder значение r<0 ? -0.5 : +0.5
25475     Записывает в p->nFloor значение 0
25476     Цикл — for(i=0; i<ArraySize(aXformType); i++)
25477       Если ( aXformType[i].nName==n && sqlite3_strnicmp(aXformType[i].zName, z, n)==0 && r>-aXformType[i].rLimit && r<aXformType[i].rLimit )
25481         Выбор ветви — switch( i )
25482           Ветка 4
25483             Вызывает assert( strcmp(aXformType[4].zName,"month")==0 )
25484             Вызывает computeYMD_HMS(p)
25485             Обновляет p->M операцией += с (int)r
25486             Записывает в x значение p->M>0 ? (p->M-1)/12 : (p->M-12)/12
25487             Обновляет p->Y операцией += с x
25488             Обновляет p->M операцией -= с x*12
25489             Вызывает computeFloor(p)
25490             Записывает в p->validJD значение 0
25491             Обновляет r операцией -= с (int)r
25492             Выходит из ближайшего цикла или switch — break;
25494           Ветка 5
25495             Объявляет — int y = (int)r;
25496             Вызывает assert( strcmp(aXformType[5].zName,"year")==0 )
25497             Вызывает computeYMD_HMS(p)
25498             Вызывает assert( p->M>=0 && p->M<=12 )
25499             Обновляет p->Y операцией += с y
25500             Вызывает computeFloor(p)
25501             Записывает в p->validJD значение 0
25502             Обновляет r операцией -= с (int)r
25503             Выходит из ближайшего цикла или switch — break;
25506         Вызывает computeJD(p)
25507         Обновляет p->iJD операцией += с (sqlite3_int64)(r*1000.0*aXformType[i].rXform + rRounder)
25508         Записывает в rc значение 0
25509         Выходит из ближайшего цикла или switch — break;
25512     Вызывает clearYMD_HMS_TZ(p)
25513     Выходит из ближайшего цикла или switch — break;
25515   Ветка default
25516     Выходит из ближайшего цикла или switch — break;
25519 Возвращает rc
```

<a id="sym-604828"></a>

## isDate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25531 · function

```
int isDate(sqlite3_context * context,int argc,sqlite3_value ** argv,DateTime * p)
```

AST · строки 25531–25568

```
25537 Объявляет — int i, n;
25538 Объявляет — const unsigned char *z;
25539 Объявляет — int eType;
25540 Вызывает memset(p, 0, sizeof(*p))
25541 Если ( argc==0 )
25542   Если ( !sqlite3NotPureFunc(context) )
25542     Возвращает 1
25543   Возвращает setDateTimeToCurrent(context, p)
25545 Если ( (eType = sqlite3_value_type(argv[0]))==SQLITE_FLOAT || eType==SQLITE_INTEGER )
25547   Вызывает setRawDateNumber(p, sqlite3_value_double(argv[0]))
25548 Иначе
25549   Записывает в z значение sqlite3_value_text(argv[0])
25550   Если ( !z || parseDateOrTime(context, (char*)z, p) )
25551     Возвращает 1
25554 Цикл — for(i=1; i<argc; i++)
25555   Записывает в z значение sqlite3_value_text(argv[i])
25556   Записывает в n значение sqlite3_value_bytes(argv[i])
25557   Если ( z==0 || parseModifier(context, (char*)z, n, p, i) )
25557     Возвращает 1
25559 Вызывает computeJD(p)
25560 Если ( p->isError || !validJulianDay(p->iJD) )
25560   Возвращает 1
25561 Если ( argc==1 && p->validYMD && p->D>28 )
25564   Вызывает assert( p->validJD )
25565   Записывает в p->validYMD значение 0
25567 Возвращает 0
```

<a id="sym-604829"></a>

## juliandayFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25581 · function

```
void juliandayFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 25581–25591

```
25586 Объявляет — DateTime x;
25587 Если ( isDate(context, argc, argv, &x)==0 )
25588   Вызывает computeJD(&x)
25589   Вызывает sqlite3_result_double(context, x.iJD/86400000.0)
```

<a id="sym-604830"></a>

## unixepochFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25599 · function

```
void unixepochFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 25599–25613

```
25604 Объявляет — DateTime x;
25605 Если ( isDate(context, argc, argv, &x)==0 )
25606   Вызывает computeJD(&x)
25607   Если ( x.useSubsec )
25608     Вызывает sqlite3_result_double(context, (x.iJD - 21086676*(i64)10000000)/1000.0)
25609   Иначе
25610     Вызывает sqlite3_result_int64(context, x.iJD/1000 - 21086676*(i64)10000)
```

<a id="sym-604831"></a>

## datetimeFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25620 · function

```
void datetimeFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 25620–25673

```
25625 Объявляет — DateTime x;
25626 Если ( isDate(context, argc, argv, &x)==0 )
25627   Объявляет — int Y, s, n;
25628   Объявляет — char zBuf[32];
25629   Вызывает computeYMD_HMS(&x)
25630   Записывает в Y значение x.Y
25631   Если ( Y<0 )
25631     Записывает в Y значение -Y
25632   Записывает в zBuf[1] значение '0' + (Y/1000)%10
25633   Записывает в zBuf[2] значение '0' + (Y/100)%10
25634   Записывает в zBuf[3] значение '0' + (Y/10)%10
25635   Записывает в zBuf[4] значение '0' + (Y)%10
25636   Записывает в zBuf[5] значение '-'
25637   Записывает в zBuf[6] значение '0' + (x.M/10)%10
25638   Записывает в zBuf[7] значение '0' + (x.M)%10
25639   Записывает в zBuf[8] значение '-'
25640   Записывает в zBuf[9] значение '0' + (x.D/10)%10
25641   Записывает в zBuf[10] значение '0' + (x.D)%10
25642   Записывает в zBuf[11] значение ' '
25643   Записывает в zBuf[12] значение '0' + (x.h/10)%10
25644   Записывает в zBuf[13] значение '0' + (x.h)%10
25645   Записывает в zBuf[14] значение ':'
25646   Записывает в zBuf[15] значение '0' + (x.m/10)%10
25647   Записывает в zBuf[16] значение '0' + (x.m)%10
25648   Записывает в zBuf[17] значение ':'
25649   Если ( x.useSubsec )
25650     Записывает в s значение (int)(1000.0*x.s + 0.5)
25651     Записывает в zBuf[18] значение '0' + (s/10000)%10
25652     Записывает в zBuf[19] значение '0' + (s/1000)%10
25653     Записывает в zBuf[20] значение '.'
25654     Записывает в zBuf[21] значение '0' + (s/100)%10
25655     Записывает в zBuf[22] значение '0' + (s/10)%10
25656     Записывает в zBuf[23] значение '0' + (s)%10
25657     Записывает в zBuf[24] значение 0
25658     Записывает в n значение 24
25659   Иначе
25660     Записывает в s значение (int)x.s
25661     Записывает в zBuf[18] значение '0' + (s/10)%10
25662     Записывает в zBuf[19] значение '0' + (s)%10
25663     Записывает в zBuf[20] значение 0
25664     Записывает в n значение 20
25666   Если ( x.Y<0 )
25667     Записывает в zBuf[0] значение '-'
25668     Вызывает sqlite3_result_text(context, zBuf, n, SQLITE_TRANSIENT)
25669   Иначе
25670     Вызывает sqlite3_result_text(context, &zBuf[1], n-1, SQLITE_TRANSIENT)
```

<a id="sym-604832"></a>

## timeFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25680 · function

```
void timeFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 25680–25715

```
25685 Объявляет — DateTime x;
25686 Если ( isDate(context, argc, argv, &x)==0 )
25687   Объявляет — int s, n;
25688   Объявляет — char zBuf[16];
25689   Вызывает computeHMS(&x)
25690   Записывает в zBuf[0] значение '0' + (x.h/10)%10
25691   Записывает в zBuf[1] значение '0' + (x.h)%10
25692   Записывает в zBuf[2] значение ':'
25693   Записывает в zBuf[3] значение '0' + (x.m/10)%10
25694   Записывает в zBuf[4] значение '0' + (x.m)%10
25695   Записывает в zBuf[5] значение ':'
25696   Если ( x.useSubsec )
25697     Записывает в s значение (int)(1000.0*x.s + 0.5)
25698     Записывает в zBuf[6] значение '0' + (s/10000)%10
25699     Записывает в zBuf[7] значение '0' + (s/1000)%10
25700     Записывает в zBuf[8] значение '.'
25701     Записывает в zBuf[9] значение '0' + (s/100)%10
25702     Записывает в zBuf[10] значение '0' + (s/10)%10
25703     Записывает в zBuf[11] значение '0' + (s)%10
25704     Записывает в zBuf[12] значение 0
25705     Записывает в n значение 12
25706   Иначе
25707     Записывает в s значение (int)x.s
25708     Записывает в zBuf[6] значение '0' + (s/10)%10
25709     Записывает в zBuf[7] значение '0' + (s)%10
25710     Записывает в zBuf[8] значение 0
25711     Записывает в n значение 8
25713   Вызывает sqlite3_result_text(context, zBuf, n, SQLITE_TRANSIENT)
```

<a id="sym-604833"></a>

## dateFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25722 · function

```
void dateFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 25722–25752

```
25727 Объявляет — DateTime x;
25728 Если ( isDate(context, argc, argv, &x)==0 )
25729   Объявляет — int Y;
25730   Объявляет — char zBuf[16];
25731   Вызывает computeYMD(&x)
25732   Записывает в Y значение x.Y
25733   Если ( Y<0 )
25733     Записывает в Y значение -Y
25734   Записывает в zBuf[1] значение '0' + (Y/1000)%10
25735   Записывает в zBuf[2] значение '0' + (Y/100)%10
25736   Записывает в zBuf[3] значение '0' + (Y/10)%10
25737   Записывает в zBuf[4] значение '0' + (Y)%10
25738   Записывает в zBuf[5] значение '-'
25739   Записывает в zBuf[6] значение '0' + (x.M/10)%10
25740   Записывает в zBuf[7] значение '0' + (x.M)%10
25741   Записывает в zBuf[8] значение '-'
25742   Записывает в zBuf[9] значение '0' + (x.D/10)%10
25743   Записывает в zBuf[10] значение '0' + (x.D)%10
25744   Записывает в zBuf[11] значение 0
25745   Если ( x.Y<0 )
25746     Записывает в zBuf[0] значение '-'
25747     Вызывает sqlite3_result_text(context, zBuf, 11, SQLITE_TRANSIENT)
25748   Иначе
25749     Вызывает sqlite3_result_text(context, &zBuf[1], 10, SQLITE_TRANSIENT)
```

<a id="sym-604834"></a>

## daysAfterJan01

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25763 · function

```
int daysAfterJan01(DateTime * pDate)
```

AST · строки 25763–25773

```
25764 Объявляет — DateTime jan01 = *pDate;
25765 Вызывает assert( jan01.validYMD )
25766 Вызывает assert( jan01.validHMS )
25767 Вызывает assert( pDate->validJD )
25768 Записывает в jan01.validJD значение 0
25769 Записывает в jan01.M значение 1
25770 Записывает в jan01.D значение 1
25771 Вызывает computeJD(&jan01)
25772 Возвращает (int)((pDate->iJD-jan01.iJD+43200000)/86400000)
```

<a id="sym-604835"></a>

## daysAfterMonday

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25783 · function

```
int daysAfterMonday(DateTime * pDate)
```

AST · строки 25783–25786

```
25784 Вызывает assert( pDate->validJD )
25785 Возвращает (int)((pDate->iJD+43200000)/86400000) % 7
```

<a id="sym-604836"></a>

## daysAfterSunday

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25796 · function

```
int daysAfterSunday(DateTime * pDate)
```

AST · строки 25796–25799

```
25797 Вызывает assert( pDate->validJD )
25798 Возвращает (int)((pDate->iJD+129600000)/86400000) % 7
```

<a id="sym-604837"></a>

## strftimeFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 25834 · function

```
void strftimeFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 25834–25995

```
25839 Объявляет — DateTime x;
25840 Объявляет — size_t i,j;
25841 Объявляет — sqlite3 *db;
25842 Объявляет — const char *zFmt;
25843 Объявляет — sqlite3_str sRes;
25846 Если ( argc==0 )
25846   Завершает вызов без значения
25847 Записывает в zFmt значение (const char*)sqlite3_value_text(argv[0])
25848 Если ( zFmt==0 || isDate(context, argc-1, argv+1, &x) )
25848   Завершает вызов без значения
25849 Записывает в db значение sqlite3_context_db_handle(context)
25850 Вызывает sqlite3StrAccumInit(&sRes, 0, 0, 0, db->aLimit[SQLITE_LIMIT_LENGTH])
25852 Вызывает computeJD(&x)
25853 Вызывает computeYMD_HMS(&x)
25854 Цикл — for(i=j=0; zFmt[i]; i++)
25855   Объявляет — char cf;
25856   Если ( zFmt[i]!='%' )
25856     Переходит к следующей итерации — continue;
25857   Если ( j<i )
25857     Вызывает sqlite3_str_append(&sRes, zFmt+j, (int)(i-j))
25858   Операция — i++
25859   Записывает в j значение i + 1
25860   Записывает в cf значение zFmt[i]
25861   Выбор ветви — switch( cf )
25862     Ветка 'd'
25863     Ветка 'e'
25864       Вызывает sqlite3_str_appendf(&sRes, cf=='d' ? "%02d" : "%2d", x.D)
25865       Выходит из ближайшего цикла или switch — break;
25867     Ветка 'f'
25868       Объявляет — double s = x.s;
25869       Если ( s>59.999 )
25869         Записывает в s значение 59.999
25870       Вызывает sqlite3_str_appendf(&sRes, "%06.3f", s)
25871       Выходит из ближайшего цикла или switch — break;
25873     Ветка 'F'
25874       Вызывает sqlite3_str_appendf(&sRes, "%04d-%02d-%02d", x.Y, x.M, x.D)
25875       Выходит из ближайшего цикла или switch — break;
25877     Ветка 'G'
25878     Ветка 'g'
25879       Объявляет — DateTime y = x;
25880       Вызывает assert( y.validJD )
25882       Обновляет y.iJD операцией += с (3 - daysAfterMonday(&x))*86400000
25883       Записывает в y.validYMD значение 0
25884       Вызывает computeYMD(&y)
25885       Если ( cf=='g' )
25886         Вызывает sqlite3_str_appendf(&sRes, "%02d", y.Y%100)
25887       Иначе
25888         Вызывает sqlite3_str_appendf(&sRes, "%04d", y.Y)
25890       Выходит из ближайшего цикла или switch — break;
25892     Ветка 'H'
25893     Ветка 'k'
25894       Вызывает sqlite3_str_appendf(&sRes, cf=='H' ? "%02d" : "%2d", x.h)
25895       Выходит из ближайшего цикла или switch — break;
25897     Ветка 'I'
25898     Ветка 'l'
25899       Объявляет — int h = x.h;
25900       Если ( h>12 )
25900         Обновляет h операцией -= с 12
25901       Если ( h==0 )
25901         Записывает в h значение 12
25902       Вызывает sqlite3_str_appendf(&sRes, cf=='I' ? "%02d" : "%2d", h)
25903       Выходит из ближайшего цикла или switch — break;
25905     Ветка 'j'
25906       Вызывает sqlite3_str_appendf(&sRes,"%03d",daysAfterJan01(&x)+1)
25907       Выходит из ближайшего цикла или switch — break;
25909     Ветка 'J'
25910       Вызывает sqlite3_str_appendf(&sRes,"%.16g",x.iJD/86400000.0)
25911       Выходит из ближайшего цикла или switch — break;
25913     Ветка 'm'
25914       Вызывает sqlite3_str_appendf(&sRes,"%02d",x.M)
25915       Выходит из ближайшего цикла или switch — break;
25917     Ветка 'M'
25918       Вызывает sqlite3_str_appendf(&sRes,"%02d",x.m)
25919       Выходит из ближайшего цикла или switch — break;
25921     Ветка 'p'
25922     Ветка 'P'
25923       Если ( x.h>=12 )
25924         Вызывает sqlite3_str_append(&sRes, cf=='p' ? "PM" : "pm", 2)
25925       Иначе
25926         Вызывает sqlite3_str_append(&sRes, cf=='p' ? "AM" : "am", 2)
25928       Выходит из ближайшего цикла или switch — break;
25930     Ветка 'R'
25931       Вызывает sqlite3_str_appendf(&sRes, "%02d:%02d", x.h, x.m)
25932       Выходит из ближайшего цикла или switch — break;
25934     Ветка 's'
25935       Если ( x.useSubsec )
25936         Вызывает sqlite3_str_appendf(&sRes,"%.3f", (x.iJD - 21086676*(i64)10000000)/1000.0)
25938       Иначе
25939         Объявляет — i64 iS = (i64)(x.iJD/1000 - 21086676*(i64)10000);
25940         Вызывает sqlite3_str_appendf(&sRes,"%lld",iS)
25942       Выходит из ближайшего цикла или switch — break;
25944     Ветка 'S'
25945       Вызывает sqlite3_str_appendf(&sRes,"%02d",(int)x.s)
25946       Выходит из ближайшего цикла или switch — break;
25948     Ветка 'T'
25949       Вызывает sqlite3_str_appendf(&sRes,"%02d:%02d:%02d", x.h, x.m, (int)x.s)
25950       Выходит из ближайшего цикла или switch — break;
25952     Ветка 'u'
25953     Ветка 'w'
25954       Объявляет — char c = (char)daysAfterSunday(&x) + '0';
25955       Если ( c=='0' && cf=='u' )
25955         Записывает в c значение '7'
25956       Вызывает sqlite3_str_appendchar(&sRes, 1, c)
25957       Выходит из ближайшего цикла или switch — break;
25959     Ветка 'U'
25960       Вызывает sqlite3_str_appendf(&sRes,"%02d", (daysAfterJan01(&x)-daysAfterSunday(&x)+7)/7)
25962       Выходит из ближайшего цикла или switch — break;
25964     Ветка 'V'
25965       Объявляет — DateTime y = x;
25967       Вызывает assert( y.validJD )
25968       Обновляет y.iJD операцией += с (3 - daysAfterMonday(&x))*86400000
25969       Записывает в y.validYMD значение 0
25970       Вызывает computeYMD(&y)
25971       Вызывает sqlite3_str_appendf(&sRes,"%02d", daysAfterJan01(&y)/7+1)
25972       Выходит из ближайшего цикла или switch — break;
25974     Ветка 'W'
25975       Вызывает sqlite3_str_appendf(&sRes,"%02d", (daysAfterJan01(&x)-daysAfterMonday(&x)+7)/7)
25977       Выходит из ближайшего цикла или switch — break;
25979     Ветка 'Y'
25980       Вызывает sqlite3_str_appendf(&sRes,"%04d",x.Y)
25981       Выходит из ближайшего цикла или switch — break;
25983     Ветка '%'
25984       Вызывает sqlite3_str_appendchar(&sRes, 1, '%')
25985       Выходит из ближайшего цикла или switch — break;
25987     Ветка default
25988       Вызывает sqlite3_str_reset(&sRes)
25989       Завершает вызов без значения
25993 Если ( j<i )
25993   Вызывает sqlite3_str_append(&sRes, zFmt+j, (int)(i-j))
25994 Вызывает sqlite3ResultStrAccum(context, &sRes)
```

<a id="sym-604838"></a>

## ctimeFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26002 · function

```
void ctimeFunc(sqlite3_context * context,int NotUsed,sqlite3_value ** NotUsed2)
```

AST · строки 26002–26009

```
26007 Вызывает UNUSED_PARAMETER2(NotUsed, NotUsed2)
26008 Вызывает timeFunc(context, 0, 0)
```

<a id="sym-604839"></a>

## cdateFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26016 · function

```
void cdateFunc(sqlite3_context * context,int NotUsed,sqlite3_value ** NotUsed2)
```

AST · строки 26016–26023

```
26021 Вызывает UNUSED_PARAMETER2(NotUsed, NotUsed2)
26022 Вызывает dateFunc(context, 0, 0)
```

<a id="sym-604840"></a>

## timediffFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26042 · function

```
void timediffFunc(sqlite3_context * context,int NotUsed1,sqlite3_value ** argv)
```

AST · строки 26042–26131

```
26047 Объявляет — char sign;
26048 Объявляет — int Y, M;
26049 Объявляет — DateTime d1, d2;
26050 Объявляет — sqlite3_str sRes;
26051 Вызывает UNUSED_PARAMETER(NotUsed1)
26052 Если ( isDate(context, 1, &argv[0], &d1) )
26052   Завершает вызов без значения
26053 Если ( isDate(context, 1, &argv[1], &d2) )
26053   Завершает вызов без значения
26054 Вызывает computeYMD_HMS(&d1)
26055 Вызывает computeYMD_HMS(&d2)
26056 Если ( d1.iJD>=d2.iJD )
26057   Записывает в sign значение '+'
26058   Записывает в Y значение d1.Y - d2.Y
26059   Если ( Y )
26060     Записывает в d2.Y значение d1.Y
26061     Записывает в d2.validJD значение 0
26062     Вызывает computeJD(&d2)
26064   Записывает в M значение d1.M - d2.M
26065   Если ( M<0 )
26066     Операция — Y--
26067     Обновляет M операцией += с 12
26069   Если ( M!=0 )
26070     Записывает в d2.M значение d1.M
26071     Записывает в d2.validJD значение 0
26072     Вызывает computeJD(&d2)
26074   Цикл с условием — while( d1.iJD<d2.iJD )
26075     Операция — M--
26076     Если ( M<0 )
26077       Записывает в M значение 11
26078       Операция — Y--
26080     Операция — d2.M--
26081     Если ( d2.M<1 )
26082       Записывает в d2.M значение 12
26083       Операция — d2.Y--
26085     Записывает в d2.validJD значение 0
26086     Вызывает computeJD(&d2)
26088   Обновляет d1.iJD операцией -= с d2.iJD
26089   Обновляет d1.iJD операцией += с (u64)1486995408 * (u64)100000
26090 Иначе
26091   Записывает в sign значение '-'
26092   Записывает в Y значение d2.Y - d1.Y
26093   Если ( Y )
26094     Записывает в d2.Y значение d1.Y
26095     Записывает в d2.validJD значение 0
26096     Вызывает computeJD(&d2)
26098   Записывает в M значение d2.M - d1.M
26099   Если ( M<0 )
26100     Операция — Y--
26101     Обновляет M операцией += с 12
26103   Если ( M!=0 )
26104     Записывает в d2.M значение d1.M
26105     Записывает в d2.validJD значение 0
26106     Вызывает computeJD(&d2)
26108   Цикл с условием — while( d1.iJD>d2.iJD )
26109     Операция — M--
26110     Если ( M<0 )
26111       Записывает в M значение 11
26112       Операция — Y--
26114     Операция — d2.M++
26115     Если ( d2.M>12 )
26116       Записывает в d2.M значение 1
26117       Операция — d2.Y++
26119     Записывает в d2.validJD значение 0
26120     Вызывает computeJD(&d2)
26122   Записывает в d1.iJD значение d2.iJD - d1.iJD
26123   Обновляет d1.iJD операцией += с (u64)1486995408 * (u64)100000
26125 Вызывает clearYMD_HMS_TZ(&d1)
26126 Вызывает computeYMD_HMS(&d1)
26127 Вызывает sqlite3StrAccumInit(&sRes, 0, 0, 0, 100)
26128 Вызывает sqlite3_str_appendf(&sRes, "%c%04d-%02d-%02d %02d:%02d:%06.3f", sign, Y, M, d1.D-1, d1.h, d1.m, d1.s)
26130 Вызывает sqlite3ResultStrAccum(context, &sRes)
```

<a id="sym-604841"></a>

## ctimestampFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26139 · function

```
void ctimestampFunc(sqlite3_context * context,int NotUsed,sqlite3_value ** NotUsed2)
```

AST · строки 26139–26146

```
26144 Вызывает UNUSED_PARAMETER2(NotUsed, NotUsed2)
26145 Вызывает datetimeFunc(context, 0, 0)
```

<a id="sym-604842"></a>

## currentTimeFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26161 · function

```
void currentTimeFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 26161–26191

```
26166 Объявляет — time_t t;
26167 Объявляет — char *zFormat = (char *)sqlite3_user_data(context);
26168 Объявляет — sqlite3_int64 iT;
26169 Объявляет — struct tm *pTm;
26170 Объявляет — struct tm sNow;
26171 Объявляет — char zBuf[20];
26173 Вызывает UNUSED_PARAMETER(argc)
26174 Вызывает UNUSED_PARAMETER(argv)
26176 Записывает в iT значение sqlite3StmtCurrentTime(context)
26177 Если ( iT<=0 )
26177   Завершает вызов без значения
26178 Записывает в t значение iT/1000 - 10000*(sqlite3_int64)21086676
26179 Ветка препроцессора — #if HAVE_GMTIME_R
26180   Записывает в pTm значение gmtime_r(&t, &sNow)
26181   Ветка препроцессора — #else
26182     Вызывает sqlite3_mutex_enter(sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MAIN))
26183     Записывает в pTm значение gmtime(&t)
26184     Если ( pTm )
26184       Вызывает memcpy(&sNow, pTm, sizeof(sNow))
26185     Вызывает sqlite3_mutex_leave(sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MAIN))
26187 Если ( pTm )
26188   Вызывает strftime(zBuf, 20, zFormat, &sNow)
26189   Вызывает sqlite3_result_text(context, zBuf, -1, SQLITE_TRANSIENT)
```

<a id="sym-604843"></a>

## datedebugFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26201 · function

```
void datedebugFunc(sqlite3_context * context,int argc,sqlite3_value ** argv)
```

AST · строки 26201–26220

```
26206 Объявляет — DateTime x;
26207 Если ( isDate(context, argc, argv, &x)==0 )
26208   Объявляет — char *zJson;
26209   Записывает в zJson значение sqlite3_mprintf( "{iJD:%lld,Y:%d,M:%d,D:%d,h:%d,m:%d,tz:%d," "s:%.3f,validJD:%d,validYMS:%d,validHMS:%d," "nFloor:%d,rawS:%d,isError:%d,useSubsec:%d," "isUtc:%d,isLocal:%d}", x.iJD, x.Y, x.M, x.D, x.h, x.m, x.tz, x.s, x.validJD, x.validYMD, x.validHMS, x.nFloor, x.rawS, x.isError, x.useSubsec, x.isUtc, x.isLocal)
26218   Вызывает sqlite3_result_text(context, zJson, -1, sqlite3_free)
```

<a id="sym-604844"></a>

## sqlite3RegisterDateTimeFunctions

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26229 · function

```
SQLITE_PRIVATE void sqlite3RegisterDateTimeFunctions(void)
```

AST с фрагментами · строки 26229–26252

```
26230 Фрагмент с неоднозначным синтаксисом — static FuncDef aDateTimeFuncs[] = {
26231 Ветка препроцессора — #ifndef SQLITE_OMIT_DATETIME_FUNCS
26232   Операция — PURE_DATE(julianday, -1, 0, 0, juliandayFunc ), PURE_DATE(unixepoch, -1, 0, 0, unixepochFunc ), PURE_DATE(date, -1, 0, 0, dateFunc ), PURE_DATE(time, -1, 0, 0, timeFunc ), PURE_DATE(datetime, -1, 0, 0, datetimeFunc ), PURE_DATE(strftime, -1, 0, 0, strftimeFunc ), PURE_DATE(timediff, 2, 0, 0, timediffFunc ), #ifdef SQLITE_DEBUG PURE_DATE(datedebug, -1, 0, 0, datedebugFunc ), #endif DFUNCTION(current_time, 0, 0, 0, ctimeFunc ), DFUNCTION(current_timestamp, 0, 0, 0, ctimestampFunc), DFUNCTION(current_date, 0, 0, 0, cdateFunc ), #else STR_FUNCTION(current_time, 0, "%H:%M:%S", 0, currentTimeFunc), STR_FUNCTION(current_date, 0, "%Y-%m-%d", 0, currentTimeFunc), STR_FUNCTION(current_timestamp, 0, "%Y-%m-%d %H:%M:%S", 0, currentTimeFunc)
26251   Вызывает sqlite3InsertBuiltinFuncs(aDateTimeFuncs, ArraySize(aDateTimeFuncs))
```

<a id="sym-604845"></a>

## sqlite3OsClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26337 · function

```
SQLITE_PRIVATE void sqlite3OsClose(sqlite3_file * pId)
```

AST · строки 26337–26342

```
26338 Если ( pId->pMethods )
26339   Вызывает pId->pMethods->xClose(pId)
26340   Записывает в pId->pMethods значение 0
```

<a id="sym-604846"></a>

## sqlite3OsRead

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26343 · function

```
SQLITE_PRIVATE int sqlite3OsRead(sqlite3_file * id,void * pBuf,int amt,i64 offset)
```

AST · строки 26343–26346

```
26344 Вызывает DO_OS_MALLOC_TEST(id)
26345 Возвращает id->pMethods->xRead(id, pBuf, amt, offset)
```

<a id="sym-604847"></a>

## sqlite3OsWrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26347 · function

```
SQLITE_PRIVATE int sqlite3OsWrite(sqlite3_file * id,const void * pBuf,int amt,i64 offset)
```

AST · строки 26347–26350

```
26348 Вызывает DO_OS_MALLOC_TEST(id)
26349 Возвращает id->pMethods->xWrite(id, pBuf, amt, offset)
```

<a id="sym-604848"></a>

## sqlite3OsTruncate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26351 · function

```
SQLITE_PRIVATE int sqlite3OsTruncate(sqlite3_file * id,i64 size)
```

Возвращает результат id->pMethods->xTruncate с аргументами id, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26351–26353

```
26352 Возвращает id->pMethods->xTruncate(id, size)
```

<a id="sym-604849"></a>

## sqlite3OsSync

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26354 · function

```
SQLITE_PRIVATE int sqlite3OsSync(sqlite3_file * id,int flags)
```

AST · строки 26354–26357

```
26355 Вызывает DO_OS_MALLOC_TEST(id)
26356 Возвращает flags ? id->pMethods->xSync(id, flags) : SQLITE_OK
```

<a id="sym-604850"></a>

## sqlite3OsFileSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26358 · function

```
SQLITE_PRIVATE int sqlite3OsFileSize(sqlite3_file * id,i64 * pSize)
```

AST · строки 26358–26361

```
26359 Вызывает DO_OS_MALLOC_TEST(id)
26360 Возвращает id->pMethods->xFileSize(id, pSize)
```

<a id="sym-604851"></a>

## sqlite3OsLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26362 · function

```
SQLITE_PRIVATE int sqlite3OsLock(sqlite3_file * id,int lockType)
```

AST · строки 26362–26366

```
26363 Вызывает DO_OS_MALLOC_TEST(id)
26364 Вызывает assert( lockType>=SQLITE_LOCK_SHARED && lockType<=SQLITE_LOCK_EXCLUSIVE )
26365 Возвращает id->pMethods->xLock(id, lockType)
```

<a id="sym-604852"></a>

## sqlite3OsUnlock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26367 · function

```
SQLITE_PRIVATE int sqlite3OsUnlock(sqlite3_file * id,int lockType)
```

AST · строки 26367–26370

```
26368 Вызывает assert( lockType==SQLITE_LOCK_NONE || lockType==SQLITE_LOCK_SHARED )
26369 Возвращает id->pMethods->xUnlock(id, lockType)
```

<a id="sym-604853"></a>

## sqlite3OsCheckReservedLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26371 · function

```
SQLITE_PRIVATE int sqlite3OsCheckReservedLock(sqlite3_file * id,int * pResOut)
```

AST · строки 26371–26374

```
26372 Вызывает DO_OS_MALLOC_TEST(id)
26373 Возвращает id->pMethods->xCheckReservedLock(id, pResOut)
```

<a id="sym-604854"></a>

## sqlite3OsFileControl

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26384 · function

```
SQLITE_PRIVATE int sqlite3OsFileControl(sqlite3_file * id,int op,void * pArg)
```

AST · строки 26384–26411

```
26385 Если ( id->pMethods==0 )
26385   Возвращает SQLITE_NOTFOUND
26386 Ветка препроцессора — #ifdef SQLITE_TEST
26387   Если ( op!=SQLITE_FCNTL_COMMIT_PHASETWO && op!=SQLITE_FCNTL_LOCK_TIMEOUT && op!=SQLITE_FCNTL_CKPT_DONE && op!=SQLITE_FCNTL_CKPT_START )
26407     Вызывает DO_OS_MALLOC_TEST(id)
26410 Возвращает id->pMethods->xFileControl(id, op, pArg)
```

<a id="sym-604855"></a>

## sqlite3OsFileControlHint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26412 · function

```
SQLITE_PRIVATE void sqlite3OsFileControlHint(sqlite3_file * id,int op,void * pArg)
```

AST · строки 26412–26414

```
26413 Если ( id->pMethods )
26413   Операция — (void)id->pMethods->xFileControl(id, op, pArg)
```

<a id="sym-604856"></a>

## sqlite3OsSectorSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26416 · function

```
SQLITE_PRIVATE int sqlite3OsSectorSize(sqlite3_file * id)
```

AST · строки 26416–26419

```
26417 Объявляет — int (*xSectorSize)(sqlite3_file*) = id->pMethods->xSectorSize;
26418 Возвращает (xSectorSize ? xSectorSize(id) : SQLITE_DEFAULT_SECTOR_SIZE)
```

<a id="sym-604857"></a>

## sqlite3OsDeviceCharacteristics

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26420 · function

```
SQLITE_PRIVATE int sqlite3OsDeviceCharacteristics(sqlite3_file * id)
```

AST · строки 26420–26423

```
26421 Если ( NEVER(id->pMethods==0) )
26421   Возвращает 0
26422 Возвращает id->pMethods->xDeviceCharacteristics(id)
```

<a id="sym-604858"></a>

## sqlite3OsShmLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26425 · function

```
SQLITE_PRIVATE int sqlite3OsShmLock(sqlite3_file * id,int offset,int n,int flags)
```

Возвращает результат id->pMethods->xShmLock с аргументами id, offset, n, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26425–26427

```
26426 Возвращает id->pMethods->xShmLock(id, offset, n, flags)
```

<a id="sym-604859"></a>

## sqlite3OsShmBarrier

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26428 · function

```
SQLITE_PRIVATE void sqlite3OsShmBarrier(sqlite3_file * id)
```

Передаёт управление id->pMethods->xShmBarrier с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 26428–26430

```
26429 Вызывает id->pMethods->xShmBarrier(id)
```

<a id="sym-604860"></a>

## sqlite3OsShmUnmap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26431 · function

```
SQLITE_PRIVATE int sqlite3OsShmUnmap(sqlite3_file * id,int deleteFlag)
```

Возвращает результат id->pMethods->xShmUnmap с аргументами id, deleteFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26431–26433

```
26432 Возвращает id->pMethods->xShmUnmap(id, deleteFlag)
```

<a id="sym-604861"></a>

## sqlite3OsShmMap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26434 · function

```
SQLITE_PRIVATE int sqlite3OsShmMap(sqlite3_file * id,int iPage,int pgsz,int bExtend,void volatile ** pp)
```

AST · строки 26434–26443

```
26441 Вызывает DO_OS_MALLOC_TEST(id)
26442 Возвращает id->pMethods->xShmMap(id, iPage, pgsz, bExtend, pp)
```

<a id="sym-604862"></a>

## sqlite3OsFetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26448 · function

```
SQLITE_PRIVATE int sqlite3OsFetch(sqlite3_file * id,i64 iOff,int iAmt,void ** pp)
```

AST · строки 26448–26451

```
26449 Вызывает DO_OS_MALLOC_TEST(id)
26450 Возвращает id->pMethods->xFetch(id, iOff, iAmt, pp)
```

<a id="sym-604863"></a>

## sqlite3OsUnfetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26452 · function

```
SQLITE_PRIVATE int sqlite3OsUnfetch(sqlite3_file * id,i64 iOff,void * p)
```

Возвращает результат id->pMethods->xUnfetch с аргументами id, iOff, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26452–26454

```
26453 Возвращает id->pMethods->xUnfetch(id, iOff, p)
```

<a id="sym-604864"></a>

## sqlite3OsFetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26457 · function

```
SQLITE_PRIVATE int sqlite3OsFetch(sqlite3_file * id,i64 iOff,int iAmt,void ** pp)
```

AST · строки 26457–26460

```
26458 Записывает в *pp значение 0
26459 Возвращает SQLITE_OK
```

<a id="sym-604865"></a>

## sqlite3OsUnfetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26461 · function

```
SQLITE_PRIVATE int sqlite3OsUnfetch(sqlite3_file * id,i64 iOff,void * p)
```

AST · строки 26461–26463

```
26462 Возвращает SQLITE_OK
```

<a id="sym-604866"></a>

## sqlite3OsOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26470 · function

```
SQLITE_PRIVATE int sqlite3OsOpen(sqlite3_vfs * pVfs,const char * zPath,sqlite3_file * pFile,int flags,int * pFlagsOut)
```

AST · строки 26470–26487

```
26477 Объявляет — int rc;
26478 Вызывает DO_OS_MALLOC_TEST(0)
26483 Вызывает assert( zPath || (flags & SQLITE_OPEN_EXCLUSIVE) )
26484 Записывает в rc значение pVfs->xOpen(pVfs, zPath, pFile, flags & 0x1087f7f, pFlagsOut)
26485 Вызывает assert( rc==SQLITE_OK || pFile->pMethods==0 )
26486 Возвращает rc
```

<a id="sym-604867"></a>

## sqlite3OsDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26488 · function

```
SQLITE_PRIVATE int sqlite3OsDelete(sqlite3_vfs * pVfs,const char * zPath,int dirSync)
```

AST · строки 26488–26492

```
26489 Вызывает DO_OS_MALLOC_TEST(0)
26490 Вызывает assert( dirSync==0 || dirSync==1 )
26491 Возвращает pVfs->xDelete!=0 ? pVfs->xDelete(pVfs, zPath, dirSync) : SQLITE_OK
```

<a id="sym-604868"></a>

## sqlite3OsAccess

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26493 · function

```
SQLITE_PRIVATE int sqlite3OsAccess(sqlite3_vfs * pVfs,const char * zPath,int flags,int * pResOut)
```

AST · строки 26493–26501

```
26499 Вызывает DO_OS_MALLOC_TEST(0)
26500 Возвращает pVfs->xAccess(pVfs, zPath, flags, pResOut)
```

<a id="sym-604869"></a>

## sqlite3OsFullPathname

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26502 · function

```
SQLITE_PRIVATE int sqlite3OsFullPathname(sqlite3_vfs * pVfs,const char * zPath,int nPathOut,char * zPathOut)
```

AST · строки 26502–26511

```
26508 Вызывает DO_OS_MALLOC_TEST(0)
26509 Записывает в zPathOut[0] значение 0
26510 Возвращает pVfs->xFullPathname(pVfs, zPath, nPathOut, zPathOut)
```

<a id="sym-604870"></a>

## sqlite3OsDlOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26513 · function

```
SQLITE_PRIVATE void * sqlite3OsDlOpen(sqlite3_vfs * pVfs,const char * zPath)
```

AST · строки 26513–26517

```
26514 Вызывает assert( zPath!=0 )
26515 Вызывает assert( strlen(zPath)<=SQLITE_MAX_PATHLEN )
26516 Возвращает pVfs->xDlOpen(pVfs, zPath)
```

<a id="sym-604871"></a>

## sqlite3OsDlError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26518 · function

```
SQLITE_PRIVATE void sqlite3OsDlError(sqlite3_vfs * pVfs,int nByte,char * zBufOut)
```

Передаёт управление pVfs->xDlError с аргументами pVfs, nByte, zBufOut. Сам вызов записан как отдельная инструкция.

AST · строки 26518–26520

```
26519 Вызывает pVfs->xDlError(pVfs, nByte, zBufOut)
```

<a id="sym-604872"></a>

## sqlite3OsDlSym

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26521 · function

```
SQLITE_PRIVATE void (*)(void) sqlite3OsDlSym(sqlite3_vfs * pVfs,void * pHdle,const char * zSym)
```

Возвращает результат pVfs->xDlSym с аргументами pVfs, pHdle, zSym. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26521–26523

```
26522 Возвращает pVfs->xDlSym(pVfs, pHdle, zSym)
```

<a id="sym-604873"></a>

## sqlite3OsDlClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26524 · function

```
SQLITE_PRIVATE void sqlite3OsDlClose(sqlite3_vfs * pVfs,void * pHandle)
```

Передаёт управление pVfs->xDlClose с аргументами pVfs, pHandle. Сам вызов записан как отдельная инструкция.

AST · строки 26524–26526

```
26525 Вызывает pVfs->xDlClose(pVfs, pHandle)
```

<a id="sym-604874"></a>

## sqlite3OsRandomness

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26528 · function

```
SQLITE_PRIVATE int sqlite3OsRandomness(sqlite3_vfs * pVfs,int nByte,char * zBufOut)
```

AST · строки 26528–26538

```
26529 Если ( sqlite3Config.iPrngSeed )
26530   Вызывает memset(zBufOut, 0, nByte)
26531   Если ( ALWAYS(nByte>(signed)sizeof(unsigned)) )
26531     Записывает в nByte значение sizeof(unsigned int)
26532   Вызывает memcpy(zBufOut, &sqlite3Config.iPrngSeed, nByte)
26533   Возвращает SQLITE_OK
26534 Иначе
26535   Возвращает pVfs->xRandomness(pVfs, nByte, zBufOut)
```

<a id="sym-604875"></a>

## sqlite3OsSleep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26539 · function

```
SQLITE_PRIVATE int sqlite3OsSleep(sqlite3_vfs * pVfs,int nMicro)
```

Возвращает результат pVfs->xSleep с аргументами pVfs, nMicro. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26539–26541

```
26540 Возвращает pVfs->xSleep(pVfs, nMicro)
```

<a id="sym-604876"></a>

## sqlite3OsGetLastError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26542 · function

```
SQLITE_PRIVATE int sqlite3OsGetLastError(sqlite3_vfs * pVfs)
```

AST · строки 26542–26544

```
26543 Возвращает pVfs->xGetLastError ? pVfs->xGetLastError(pVfs, 0, 0) : 0
```

<a id="sym-604877"></a>

## sqlite3OsCurrentTimeInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26545 · function

```
SQLITE_PRIVATE int sqlite3OsCurrentTimeInt64(sqlite3_vfs * pVfs,sqlite3_int64 * pTimeOut)
```

AST · строки 26545–26561

```
26546 Объявляет — int rc;
26553 Если ( pVfs->iVersion>=2 && pVfs->xCurrentTimeInt64 )
26554   Записывает в rc значение pVfs->xCurrentTimeInt64(pVfs, pTimeOut)
26555 Иначе
26556   Объявляет — double r;
26557   Записывает в rc значение pVfs->xCurrentTime(pVfs, &r)
26558   Записывает в *pTimeOut значение (sqlite3_int64)(r*86400000.0)
26560 Возвращает rc
```

<a id="sym-604878"></a>

## sqlite3OsOpenMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26563 · function

```
SQLITE_PRIVATE int sqlite3OsOpenMalloc(sqlite3_vfs * pVfs,const char * zFile,sqlite3_file ** ppFile,int flags,int * pOutFlags)
```

AST · строки 26563–26587

```
26570 Объявляет — int rc;
26571 Объявляет — sqlite3_file *pFile;
26572 Записывает в pFile значение (sqlite3_file *)sqlite3MallocZero(pVfs->szOsFile)
26573 Если ( pFile )
26574   Записывает в rc значение sqlite3OsOpen(pVfs, zFile, pFile, flags, pOutFlags)
26575   Если ( rc!=SQLITE_OK )
26576     Вызывает sqlite3_free(pFile)
26577     Записывает в *ppFile значение 0
26578   Иначе
26579     Записывает в *ppFile значение pFile
26581 Иначе
26582   Записывает в *ppFile значение 0
26583   Записывает в rc значение SQLITE_NOMEM_BKPT
26585 Вызывает assert( *ppFile!=0 || rc!=SQLITE_OK )
26586 Возвращает rc
```

<a id="sym-604879"></a>

## sqlite3OsCloseFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26588 · function

```
SQLITE_PRIVATE void sqlite3OsCloseFree(sqlite3_file * pFile)
```

AST · строки 26588–26592

```
26589 Вызывает assert( pFile )
26590 Вызывает sqlite3OsClose(pFile)
26591 Вызывает sqlite3_free(pFile)
```

<a id="sym-604880"></a>

## sqlite3OsInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26600 · function

```
SQLITE_PRIVATE int sqlite3OsInit(void)
```

AST · строки 26600–26605

```
26601 Объявляет — void *p = sqlite3_malloc(10);
26602 Если ( p==0 )
26602   Возвращает SQLITE_NOMEM_BKPT
26603 Вызывает sqlite3_free(p)
26604 Возвращает sqlite3_os_init()
```

<a id="sym-604881"></a>

## sqlite3_vfs_find

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26617 · function

```
SQLITE_API sqlite3_vfs * sqlite3_vfs_find(const char * zVfs)
```

Границы Ctags · строки 26617–26636

```
26618 Объявляет — sqlite3_vfs *pVfs = 0;
26619 Ветка препроцессора — #if SQLITE_THREADSAFE
26620   Объявляет — sqlite3_mutex *mutex;
26622 Ветка препроцессора — #ifndef SQLITE_OMIT_AUTOINIT
26623   Объявляет — int rc = sqlite3_initialize();
26624   Если ( rc )
26624     Возвращает 0
26626 Ветка препроцессора — #if SQLITE_THREADSAFE
26627   Записывает в mutex значение sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MAIN)
26629 Вызывает sqlite3_mutex_enter(mutex)
26630 Цикл — for(pVfs = vfsList; pVfs; pVfs=pVfs->pNext)
26631   Если ( zVfs==0 )
26631     Выходит из ближайшего цикла или switch — break;
26632   Если ( strcmp(zVfs, pVfs->zName)==0 )
26632     Выходит из ближайшего цикла или switch — break;
26634 Вызывает sqlite3_mutex_leave(mutex)
26635 Возвращает pVfs
```

<a id="sym-604882"></a>

## vfsUnlink

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26641 · function

```
void vfsUnlink(sqlite3_vfs * pVfs)
```

AST · строки 26641–26656

```
26642 Вызывает assert( sqlite3_mutex_held(sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MAIN)) )
26643 Если ( pVfs==0 )
26645 Иначе
26645   Если ( vfsList==pVfs )
26646     Записывает в vfsList значение pVfs->pNext
26647   Иначе
26647     Если ( vfsList )
26648       Объявляет — sqlite3_vfs *p = vfsList;
26649       Цикл с условием — while( p->pNext && p->pNext!=pVfs )
26650         Записывает в p значение p->pNext
26652       Если ( p->pNext==pVfs )
26653         Записывает в p->pNext значение pVfs->pNext
```

<a id="sym-604883"></a>

## sqlite3_vfs_register

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26663 · function

```
SQLITE_API int sqlite3_vfs_register(sqlite3_vfs * pVfs,int makeDflt)
```

AST с фрагментами · строки 26663–26686

```
26664 Вызывает MUTEX_LOGIC(sqlite3_mutex *mutex;)
26665 Ветка препроцессора — #ifndef SQLITE_OMIT_AUTOINIT
26666   Объявляет — int rc = sqlite3_initialize();
26667   Если ( rc )
26667     Возвращает rc
26669 Ветка препроцессора — #ifdef SQLITE_ENABLE_API_ARMOR
26670   Если ( pVfs==0 )
26670     Возвращает SQLITE_MISUSE_BKPT
26673 Вызывает MUTEX_LOGIC( mutex = sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MAIN); )
26674 Вызывает sqlite3_mutex_enter(mutex)
26675 Вызывает vfsUnlink(pVfs)
26676 Если ( makeDflt || vfsList==0 )
26677   Записывает в pVfs->pNext значение vfsList
26678   Записывает в vfsList значение pVfs
26679 Иначе
26680   Записывает в pVfs->pNext значение vfsList->pNext
26681   Записывает в vfsList->pNext значение pVfs
26683 Вызывает assert(vfsList)
26684 Вызывает sqlite3_mutex_leave(mutex)
26685 Возвращает SQLITE_OK
```

<a id="sym-604884"></a>

## sqlite3_vfs_unregister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26691 · function

```
SQLITE_API int sqlite3_vfs_unregister(sqlite3_vfs * pVfs)
```

AST с фрагментами · строки 26691–26702

```
26692 Вызывает MUTEX_LOGIC(sqlite3_mutex *mutex;)
26693 Ветка препроцессора — #ifndef SQLITE_OMIT_AUTOINIT
26694   Объявляет — int rc = sqlite3_initialize();
26695   Если ( rc )
26695     Возвращает rc
26697 Вызывает MUTEX_LOGIC( mutex = sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MAIN); )
26698 Вызывает sqlite3_mutex_enter(mutex)
26699 Вызывает vfsUnlink(pVfs)
26700 Вызывает sqlite3_mutex_leave(mutex)
26701 Возвращает SQLITE_OK
```

<a id="sym-604885"></a>

## sqlite3BenignMallocHooks

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26765 · function

```
SQLITE_PRIVATE void sqlite3BenignMallocHooks(void (* xBenignBegin)(void),void (* xBenignEnd)(void))
```

AST · строки 26765–26772

```
26769 Операция — wsdHooksInit
26770 Записывает в wsdHooks.xBenignBegin значение xBenignBegin
26771 Записывает в wsdHooks.xBenignEnd значение xBenignEnd
```

<a id="sym-604886"></a>

## sqlite3BeginBenignMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26779 · function

```
SQLITE_PRIVATE void sqlite3BeginBenignMalloc(void)
```

AST · строки 26779–26784

```
26780 Операция — wsdHooksInit
26781 Если ( wsdHooks.xBenignBegin )
26782   Вызывает wsdHooks.xBenignBegin()
```

<a id="sym-604887"></a>

## sqlite3EndBenignMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26785 · function

```
SQLITE_PRIVATE void sqlite3EndBenignMalloc(void)
```

AST · строки 26785–26790

```
26786 Операция — wsdHooksInit
26787 Если ( wsdHooks.xBenignEnd )
26788   Вызывает wsdHooks.xBenignEnd()
```

<a id="sym-604888"></a>

## sqlite3MemMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26826 · function

```
void * sqlite3MemMalloc(int nByte)
```

AST · строки 26826–26826

```
26826 Возвращает 0
```

<a id="sym-604889"></a>

## sqlite3MemFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26827 · function

```
void sqlite3MemFree(void * pPrior)
```

AST · строки 26827–26827

```
26827 Завершает вызов без значения
```

<a id="sym-604890"></a>

## sqlite3MemRealloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26828 · function

```
void * sqlite3MemRealloc(void * pPrior,int nByte)
```

AST · строки 26828–26828

```
26828 Возвращает 0
```

<a id="sym-604891"></a>

## sqlite3MemSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26829 · function

```
int sqlite3MemSize(void * pPrior)
```

AST · строки 26829–26829

```
26829 Возвращает 0
```

<a id="sym-604892"></a>

## sqlite3MemRoundup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26830 · function

```
int sqlite3MemRoundup(int n)
```

AST · строки 26830–26830

```
26830 Возвращает n
```

<a id="sym-604893"></a>

## sqlite3MemInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26831 · function

```
int sqlite3MemInit(void * NotUsed)
```

AST · строки 26831–26831

```
26831 Возвращает SQLITE_OK
```

<a id="sym-604894"></a>

## sqlite3MemShutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26832 · function

```
void sqlite3MemShutdown(void * NotUsed)
```

AST · строки 26832–26832

```
26832 Завершает вызов без значения
```

<a id="sym-604895"></a>

## sqlite3MemSetDefault

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26840 · function

```
SQLITE_PRIVATE void sqlite3MemSetDefault(void)
```

AST · строки 26840–26852

```
26841 Объявляет — static const sqlite3_mem_methods defaultMethods = { sqlite3MemMalloc, sqlite3MemFree, sqlite3MemRealloc, sqlite3MemSize, sqlite3MemRoundup, sqlite3MemInit, sqlite3MemShutdown, 0 };
26851 Вызывает sqlite3_config(SQLITE_CONFIG_MALLOC, &defaultMethods)
```

<a id="sym-604896"></a>

## sqlite3MemMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 26985 · function

```
void * sqlite3MemMalloc(int nByte)
```

AST · строки 26985–27009

```
26986 Ветка препроцессора — #ifdef SQLITE_MALLOCSIZE
26987   Объявляет — void *p;
26988   Вызывает testcase( ROUND8(nByte)==nByte )
26989   Записывает в p значение SQLITE_MALLOC( nByte )
26990   Если ( p==0 )
26991     Вызывает testcase( sqlite3GlobalConfig.xLog!=0 )
26992     Вызывает sqlite3_log(SQLITE_NOMEM, "failed to allocate %u bytes of memory", nByte)
26994   Возвращает p
26995   Ветка препроцессора — #else
26996     Объявляет — sqlite3_int64 *p;
26997     Вызывает assert( nByte>0 )
26998     Вызывает testcase( ROUND8(nByte)!=nByte )
26999     Записывает в p значение SQLITE_MALLOC( nByte+8 )
27000     Если ( p )
27001       Записывает в p[0] значение nByte
27002       Операция — p++
27003     Иначе
27004       Вызывает testcase( sqlite3GlobalConfig.xLog!=0 )
27005       Вызывает sqlite3_log(SQLITE_NOMEM, "failed to allocate %u bytes of memory", nByte)
27007     Возвращает (void *)p
```

<a id="sym-604897"></a>

## sqlite3MemFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27019 · function

```
void sqlite3MemFree(void * pPrior)
```

AST · строки 27019–27028

```
27020 Ветка препроцессора — #ifdef SQLITE_MALLOCSIZE
27021   Вызывает SQLITE_FREE(pPrior)
27022   Ветка препроцессора — #else
27023     Объявляет — sqlite3_int64 *p = (sqlite3_int64*)pPrior;
27024     Вызывает assert( pPrior!=0 )
27025     Операция — p--
27026     Вызывает SQLITE_FREE(p)
```

<a id="sym-604898"></a>

## sqlite3MemSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27034 · function

```
int sqlite3MemSize(void * pPrior)
```

AST · строки 27034–27045

```
27035 Ветка препроцессора — #ifdef SQLITE_MALLOCSIZE
27036   Вызывает assert( pPrior!=0 )
27037   Возвращает (int)SQLITE_MALLOCSIZE(pPrior)
27038   Ветка препроцессора — #else
27039     Объявляет — sqlite3_int64 *p;
27040     Вызывает assert( pPrior!=0 )
27041     Записывает в p значение (sqlite3_int64*)pPrior
27042     Операция — p--
27043     Возвращает (int)p[0]
```

<a id="sym-604899"></a>

## sqlite3MemRealloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27057 · function

```
void * sqlite3MemRealloc(void * pPrior,int nByte)
```

AST · строки 27057–27084

```
27058 Ветка препроцессора — #ifdef SQLITE_MALLOCSIZE
27059   Объявляет — void *p = SQLITE_REALLOC(pPrior, nByte);
27060   Если ( p==0 )
27061     Вызывает testcase( sqlite3GlobalConfig.xLog!=0 )
27062     Вызывает sqlite3_log(SQLITE_NOMEM, "failed memory resize %u to %u bytes", SQLITE_MALLOCSIZE(pPrior), nByte)
27066   Возвращает p
27067   Ветка препроцессора — #else
27068     Объявляет — sqlite3_int64 *p = (sqlite3_int64*)pPrior;
27069     Вызывает assert( pPrior!=0 && nByte>0 )
27070     Вызывает assert( nByte==ROUND8(nByte) )
27071     Операция — p--
27072     Записывает в p значение SQLITE_REALLOC(p, nByte+8 )
27073     Если ( p )
27074       Записывает в p[0] значение nByte
27075       Операция — p++
27076     Иначе
27077       Вызывает testcase( sqlite3GlobalConfig.xLog!=0 )
27078       Вызывает sqlite3_log(SQLITE_NOMEM, "failed memory resize %u to %u bytes", sqlite3MemSize(pPrior), nByte)
27082     Возвращает (void*)p
```

<a id="sym-604900"></a>

## sqlite3MemRoundup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27089 · function

```
int sqlite3MemRoundup(int n)
```

Возвращает результат ROUND8 с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27089–27091

```
27090 Возвращает ROUND8(n)
```

<a id="sym-604901"></a>

## sqlite3MemInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27096 · function

```
int sqlite3MemInit(void * NotUsed)
```

AST · строки 27096–27118

```
27097 Ветка препроцессора — #if defined(__APPLE__) && !defined(SQLITE_WITHOUT_ZONEMALLOC)
27098   Объявляет — int cpuCount;
27099   Объявляет — size_t len;
27100   Если ( _sqliteZone_ )
27101     Возвращает SQLITE_OK
27103   Записывает в len значение sizeof(cpuCount)
27105   Вызывает sysctlbyname("hw.ncpu", &cpuCount, &len, NULL, 0)
27106   Если ( cpuCount>1 )
27108     Записывает в _sqliteZone_ значение malloc_default_zone()
27109   Иначе
27112     Записывает в _sqliteZone_ значение malloc_create_zone(4096, 0)
27113     Вызывает malloc_set_zone_name(_sqliteZone_, "Sqlite_Heap")
27116 Вызывает UNUSED_PARAMETER(NotUsed)
27117 Возвращает SQLITE_OK
```

<a id="sym-604902"></a>

## sqlite3MemShutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27123 · function

```
void sqlite3MemShutdown(void * NotUsed)
```

AST · строки 27123–27126

```
27124 Вызывает UNUSED_PARAMETER(NotUsed)
27125 Завершает вызов без значения
```

<a id="sym-604903"></a>

## sqlite3MemSetDefault

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27134 · function

```
SQLITE_PRIVATE void sqlite3MemSetDefault(void)
```

AST · строки 27134–27146

```
27135 Объявляет — static const sqlite3_mem_methods defaultMethods = { sqlite3MemMalloc, sqlite3MemFree, sqlite3MemRealloc, sqlite3MemSize, sqlite3MemRoundup, sqlite3MemInit, sqlite3MemShutdown, 0 };
27145 Вызывает sqlite3_config(SQLITE_CONFIG_MALLOC, &defaultMethods)
```

<a id="sym-604904"></a>

## backtrace

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27185 · prototype

```
int backtrace(void **,int)
```

[Одноимённые определения макроса](macros.md#macro-2265)

<a id="sym-604905"></a>

## backtrace_symbols_fd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27186 · prototype

```
void backtrace_symbols_fd(void * const *,int,int)
```

[Одноимённые определения макроса](macros.md#macro-2266)

Употребления имени в той же области · [строка 27647](symbols-0605.md#sym-604924)

<a id="sym-604906"></a>

## adjustStats

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27280 · function

```
void adjustStats(int iSize,int increment)
```

AST · строки 27280–27295

```
27281 Объявляет — int i = ROUND8(iSize)/8;
27282 Если ( i>NCSIZE-1 )
27283   Записывает в i значение NCSIZE - 1
27285 Если ( increment>0 )
27286   Операция — mem.nAlloc[i]++
27287   Операция — mem.nCurrent[i]++
27288   Если ( mem.nCurrent[i]>mem.mxCurrent[i] )
27289     Записывает в mem.mxCurrent[i] значение mem.nCurrent[i]
27291 Иначе
27292   Операция — mem.nCurrent[i]--
27293   Вызывает assert( mem.nCurrent[i]>=0 )
```

<a id="sym-604907"></a>

## sqlite3MemsysGetHeader

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27303 · function

```
struct:MemBlockHdr * sqlite3MemsysGetHeader(const void * pAllocation)
```

AST · строки 27303–27322

```
27304 Объявляет — struct MemBlockHdr *p;
27305 Объявляет — int *pInt;
27306 Объявляет — u8 *pU8;
27307 Объявляет — int nReserve;
27309 Записывает в p значение (struct MemBlockHdr*)pAllocation
27310 Операция — p--
27311 Вызывает assert( p->iForeGuard==(int)FOREGUARD )
27312 Записывает в nReserve значение ROUND8(p->iSize)
27313 Записывает в pInt значение (int*)pAllocation
27314 Записывает в pU8 значение (u8*)pAllocation
27315 Вызывает assert( pInt[nReserve/sizeof(int)]==(int)REARGUARD )
27320 Цикл с условием — while( nReserve-- > p->iSize )
27320   Вызывает assert( pU8[nReserve]==0x65 )
27321 Возвращает p
```

<a id="sym-604908"></a>

## sqlite3MemSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27327 · function

```
int sqlite3MemSize(void * p)
```

AST · строки 27327–27334

```
27328 Объявляет — struct MemBlockHdr *pHdr;
27329 Если ( !p )
27330   Возвращает 0
27332 Записывает в pHdr значение sqlite3MemsysGetHeader(p)
27333 Возвращает (int)pHdr->iSize
```

<a id="sym-604909"></a>

## sqlite3MemInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27339 · function

```
int sqlite3MemInit(void * NotUsed)
```

AST · строки 27339–27348

```
27340 Вызывает UNUSED_PARAMETER(NotUsed)
27341 Вызывает assert( (sizeof(struct MemBlockHdr)&7) == 0 )
27342 Если ( !sqlite3GlobalConfig.bMemstat )
27345   Записывает в mem.mutex значение sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MEM)
27347 Возвращает SQLITE_OK
```

<a id="sym-604910"></a>

## sqlite3MemShutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27353 · function

```
void sqlite3MemShutdown(void * NotUsed)
```

AST · строки 27353–27356

```
27354 Вызывает UNUSED_PARAMETER(NotUsed)
27355 Записывает в mem.mutex значение 0
```

<a id="sym-604911"></a>

## sqlite3MemRoundup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27361 · function

```
int sqlite3MemRoundup(int n)
```

Возвращает результат ROUND8 с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27361–27363

```
27362 Возвращает ROUND8(n)
```

<a id="sym-604912"></a>

## randomFill

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27370 · function

```
void randomFill(char * pBuf,int nByte)
```

AST · строки 27370–27388

```
27371 Объявляет — unsigned int x, y, r;
27372 Записывает в x значение SQLITE_PTR_TO_INT(pBuf)
27373 Записывает в y значение nByte | 1
27374 Цикл с условием — while( nByte >= 4 )
27375   Записывает в x значение (x>>1) ^ (-(int)(x&1) & 0xd0000001)
27376   Записывает в y значение y*1103515245 + 12345
27377   Записывает в r значение x ^ y
27378   Записывает в *(int*)pBuf значение r
27379   Обновляет pBuf операцией += с 4
27380   Обновляет nByte операцией -= с 4
27382 Цикл с условием — while( nByte-- > 0 )
27383   Записывает в x значение (x>>1) ^ (-(int)(x&1) & 0xd0000001)
27384   Записывает в y значение y*1103515245 + 12345
27385   Записывает в r значение x ^ y
27386   Записывает в *(pBuf++) значение r & 0xff
```

<a id="sym-604913"></a>

## sqlite3MemMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27393 · function

```
void * sqlite3MemMalloc(int nByte)
```

AST · строки 27393–27447

```
27394 Объявляет — struct MemBlockHdr *pHdr;
27395 Объявляет — void **pBt;
27396 Объявляет — char *z;
27397 Объявляет — int *pInt;
27398 Объявляет — void *p = 0;
27399 Объявляет — int totalSize;
27400 Объявляет — int nReserve;
27401 Вызывает sqlite3_mutex_enter(mem.mutex)
27402 Вызывает assert( mem.disallow==0 )
27403 Записывает в nReserve значение ROUND8(nByte)
27404 Записывает в totalSize значение nReserve + sizeof(*pHdr) + sizeof(int) + mem.nBacktrace*sizeof(void*) + mem.nTitle
27406 Записывает в p значение malloc(totalSize)
27407 Если ( p )
27408   Записывает в z значение p
27409   Записывает в pBt значение (void**)&z[mem.nTitle]
27410   Записывает в pHdr значение (struct MemBlockHdr*)&pBt[mem.nBacktrace]
27411   Записывает в pHdr->pNext значение 0
27412   Записывает в pHdr->pPrev значение mem.pLast
27413   Если ( mem.pLast )
27414     Записывает в mem.pLast->pNext значение pHdr
27415   Иначе
27416     Записывает в mem.pFirst значение pHdr
27418   Записывает в mem.pLast значение pHdr
27419   Записывает в pHdr->iForeGuard значение FOREGUARD
27420   Записывает в pHdr->eType значение MEMTYPE_HEAP
27421   Записывает в pHdr->nBacktraceSlots значение mem.nBacktrace
27422   Записывает в pHdr->nTitle значение mem.nTitle
27423   Если ( mem.nBacktrace )
27424     Объявляет — void *aAddr[40];
27425     Записывает в pHdr->nBacktrace значение backtrace(aAddr, mem.nBacktrace+1)-1
27426     Вызывает memcpy(pBt, &aAddr[1], pHdr->nBacktrace*sizeof(void*))
27427     Вызывает assert(pBt[0])
27428     Если ( mem.xBacktrace )
27429       Вызывает mem.xBacktrace(nByte, pHdr->nBacktrace-1, &aAddr[1])
27431   Иначе
27432     Записывает в pHdr->nBacktrace значение 0
27434   Если ( mem.nTitle )
27435     Вызывает memcpy(z, mem.zTitle, mem.nTitle)
27437   Записывает в pHdr->iSize значение nByte
27438   Вызывает adjustStats(nByte, +1)
27439   Записывает в pInt значение (int*)&pHdr[1]
27440   Записывает в pInt[nReserve/sizeof(int)] значение REARGUARD
27441   Вызывает randomFill((char*)pInt, nByte)
27442   Вызывает memset(((char*)pInt)+nByte, 0x65, nReserve-nByte)
27443   Записывает в p значение (void*)pInt
27445 Вызывает sqlite3_mutex_leave(mem.mutex)
27446 Возвращает p
```

<a id="sym-604914"></a>

## sqlite3MemFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27452 · function

```
void sqlite3MemFree(void * pPrior)
```

AST · строки 27452–27483

```
27453 Объявляет — struct MemBlockHdr *pHdr;
27454 Объявляет — void **pBt;
27455 Объявляет — char *z;
27456 Вызывает assert( sqlite3GlobalConfig.bMemstat || sqlite3GlobalConfig.bCoreMutex==0 || mem.mutex!=0 )
27458 Записывает в pHdr значение sqlite3MemsysGetHeader(pPrior)
27459 Записывает в pBt значение (void**)pHdr
27460 Обновляет pBt операцией -= с pHdr->nBacktraceSlots
27461 Вызывает sqlite3_mutex_enter(mem.mutex)
27462 Если ( pHdr->pPrev )
27463   Вызывает assert( pHdr->pPrev->pNext==pHdr )
27464   Записывает в pHdr->pPrev->pNext значение pHdr->pNext
27465 Иначе
27466   Вызывает assert( mem.pFirst==pHdr )
27467   Записывает в mem.pFirst значение pHdr->pNext
27469 Если ( pHdr->pNext )
27470   Вызывает assert( pHdr->pNext->pPrev==pHdr )
27471   Записывает в pHdr->pNext->pPrev значение pHdr->pPrev
27472 Иначе
27473   Вызывает assert( mem.pLast==pHdr )
27474   Записывает в mem.pLast значение pHdr->pPrev
27476 Записывает в z значение (char*)pBt
27477 Обновляет z операцией -= с pHdr->nTitle
27478 Вызывает adjustStats((int)pHdr->iSize, -1)
27479 Вызывает randomFill(z, sizeof(void*)*pHdr->nBacktraceSlots + sizeof(*pHdr) + (int)pHdr->iSize + sizeof(int) + pHdr->nTitle)
27481 Вызывает free(z)
27482 Вызывает sqlite3_mutex_leave(mem.mutex)
```

<a id="sym-604915"></a>

## sqlite3MemRealloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27494 · function

```
void * sqlite3MemRealloc(void * pPrior,int nByte)
```

AST · строки 27494–27509

```
27495 Объявляет — struct MemBlockHdr *pOldHdr;
27496 Объявляет — void *pNew;
27497 Вызывает assert( mem.disallow==0 )
27498 Вызывает assert( (nByte & 7)==0 )
27499 Записывает в pOldHdr значение sqlite3MemsysGetHeader(pPrior)
27500 Записывает в pNew значение sqlite3MemMalloc(nByte)
27501 Если ( pNew )
27502   Вызывает memcpy(pNew, pPrior, (int)(nByte<pOldHdr->iSize ? nByte : pOldHdr->iSize))
27503   Если ( nByte>pOldHdr->iSize )
27504     Вызывает randomFill(&((char*)pNew)[pOldHdr->iSize], nByte - (int)pOldHdr->iSize)
27506   Вызывает sqlite3MemFree(pPrior)
27508 Возвращает pNew
```

<a id="sym-604916"></a>

## sqlite3MemSetDefault

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27515 · function

```
SQLITE_PRIVATE void sqlite3MemSetDefault(void)
```

AST · строки 27515–27527

```
27516 Объявляет — static const sqlite3_mem_methods defaultMethods = { sqlite3MemMalloc, sqlite3MemFree, sqlite3MemRealloc, sqlite3MemSize, sqlite3MemRoundup, sqlite3MemInit, sqlite3MemShutdown, 0 };
27526 Вызывает sqlite3_config(SQLITE_CONFIG_MALLOC, &defaultMethods)
```

<a id="sym-604917"></a>

## sqlite3MemdebugSetType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27532 · function

```
SQLITE_PRIVATE void sqlite3MemdebugSetType(void * p,u8 eType)
```

AST · строки 27532–27539

```
27533 Если ( p && sqlite3GlobalConfig.m.xFree==sqlite3MemFree )
27534   Объявляет — struct MemBlockHdr *pHdr;
27535   Записывает в pHdr значение sqlite3MemsysGetHeader(p)
27536   Вызывает assert( pHdr->iForeGuard==FOREGUARD )
27537   Записывает в pHdr->eType значение eType
```

<a id="sym-604918"></a>

## sqlite3MemdebugHasType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27550 · function

```
SQLITE_PRIVATE int sqlite3MemdebugHasType(const void * p,u8 eType)
```

AST · строки 27550–27561

```
27551 Объявляет — int rc = 1;
27552 Если ( p && sqlite3GlobalConfig.m.xFree==sqlite3MemFree )
27553   Объявляет — struct MemBlockHdr *pHdr;
27554   Записывает в pHdr значение sqlite3MemsysGetHeader(p)
27555   Вызывает assert( pHdr->iForeGuard==FOREGUARD )
27556   Если ( (pHdr->eType&eType)==0 )
27557     Записывает в rc значение 0
27560 Возвращает rc
```

<a id="sym-604919"></a>

## sqlite3MemdebugNoType

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27572 · function

```
SQLITE_PRIVATE int sqlite3MemdebugNoType(const void * p,u8 eType)
```

AST · строки 27572–27583

```
27573 Объявляет — int rc = 1;
27574 Если ( p && sqlite3GlobalConfig.m.xFree==sqlite3MemFree )
27575   Объявляет — struct MemBlockHdr *pHdr;
27576   Записывает в pHdr значение sqlite3MemsysGetHeader(p)
27577   Вызывает assert( pHdr->iForeGuard==FOREGUARD )
27578   Если ( (pHdr->eType&eType)!=0 )
27579     Записывает в rc значение 0
27582 Возвращает rc
```

<a id="sym-604920"></a>

## sqlite3MemdebugBacktrace

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27590 · function

```
SQLITE_PRIVATE void sqlite3MemdebugBacktrace(int depth)
```

AST · строки 27590–27595

```
27591 Если ( depth<0 )
27591   Записывает в depth значение 0
27592 Если ( depth>20 )
27592   Записывает в depth значение 20
27593 Записывает в depth значение (depth+1)&0xfe
27594 Записывает в mem.nBacktrace значение depth
```

<a id="sym-604921"></a>

## sqlite3MemdebugBacktraceCallback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27597 · function

```
SQLITE_PRIVATE void sqlite3MemdebugBacktraceCallback(void (* xBacktrace)(int,int,void **))
```

Выполняет присваивание mem.xBacktrace из xBacktrace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27597–27599

```
27598 Записывает в mem.xBacktrace значение xBacktrace
```

<a id="sym-604922"></a>

## sqlite3MemdebugSettitle

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27604 · function

```
SQLITE_PRIVATE void sqlite3MemdebugSettitle(const char * zTitle)
```

AST · строки 27604–27612

```
27605 Объявляет — unsigned int n = sqlite3Strlen30(zTitle) + 1;
27606 Вызывает sqlite3_mutex_enter(mem.mutex)
27607 Если ( n>=sizeof(mem.zTitle) )
27607   Записывает в n значение sizeof(mem.zTitle)-1
27608 Вызывает memcpy(mem.zTitle, zTitle, n)
27609 Записывает в mem.zTitle[n] значение 0
27610 Записывает в mem.nTitle значение ROUND8(n)
27611 Вызывает sqlite3_mutex_leave(mem.mutex)
```

<a id="sym-604923"></a>

## sqlite3MemdebugSync

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27614 · function

```
SQLITE_PRIVATE void sqlite3MemdebugSync()
```

AST · строки 27614–27621

```
27615 Объявляет — struct MemBlockHdr *pHdr;
27616 Цикл — for(pHdr=mem.pFirst; pHdr; pHdr=pHdr->pNext)
27617   Объявляет — void **pBt = (void**)pHdr;
27618   Обновляет pBt операцией -= с pHdr->nBacktraceSlots
27619   Вызывает mem.xBacktrace((int)pHdr->iSize, pHdr->nBacktrace-1, &pBt[1])
```

<a id="sym-604924"></a>

## sqlite3MemdebugDump

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27627 · function

```
SQLITE_PRIVATE void sqlite3MemdebugDump(const char * zFilename)
```

AST · строки 27627–27664

```
27628 Объявляет — FILE *out;
27629 Объявляет — struct MemBlockHdr *pHdr;
27630 Объявляет — void **pBt;
27631 Объявляет — int i;
27632 Записывает в out значение fopen(zFilename, "w")
27633 Если ( out==0 )
27634   Вызывает fprintf(stderr, "** Unable to output memory debug output log: %s **\n", zFilename)
27636   Завершает вызов без значения
27638 Цикл — for(pHdr=mem.pFirst; pHdr; pHdr=pHdr->pNext)
27639   Объявляет — char *z = (char*)pHdr;
27640   Обновляет z операцией -= с pHdr->nBacktraceSlots*sizeof(void*) + pHdr->nTitle
27641   Вызывает fprintf(out, "**** %lld bytes at %p from %s ****\n", pHdr->iSize, &pHdr[1], pHdr->nTitle ? z : "???")
27643   Если ( pHdr->nBacktrace )
27644     Вызывает fflush(out)
27645     Записывает в pBt значение (void**)pHdr
27646     Обновляет pBt операцией -= с pHdr->nBacktraceSlots
27647     Вызывает backtrace_symbols_fd(pBt, pHdr->nBacktrace, fileno(out))
27648     Вызывает fprintf(out, "\n")
27651 Вызывает fprintf(out, "COUNTS:\n")
27652 Цикл — for(i=0; i<NCSIZE-1; i++)
27653   Если ( mem.nAlloc[i] )
27654     Вызывает fprintf(out, "   %5d: %10d %10d %10d\n", i*8, mem.nAlloc[i], mem.nCurrent[i], mem.mxCurrent[i])
27658 Если ( mem.nAlloc[NCSIZE-1] )
27659   Вызывает fprintf(out, "   %5d: %10d %10d %10d\n", NCSIZE*8-8, mem.nAlloc[NCSIZE-1], mem.nCurrent[NCSIZE-1], mem.mxCurrent[NCSIZE-1])
27663 Вызывает fclose(out)
```

<a id="sym-604925"></a>

## sqlite3MemdebugMallocCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27669 · function

```
SQLITE_PRIVATE int sqlite3MemdebugMallocCount()
```

AST · строки 27669–27676

```
27670 Объявляет — int i;
27671 Объявляет — int nTotal = 0;
27672 Цикл — for(i=0; i<NCSIZE; i++)
27673   Обновляет nTotal операцией += с mem.nAlloc[i]
27675 Возвращает nTotal
```

<a id="sym-604926"></a>

## memsys3UnlinkFromList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27829 · function

```
void memsys3UnlinkFromList(u32 i,u32 * pRoot)
```

AST · строки 27829–27843

```
27830 Объявляет — u32 next = mem3.aPool[i].u.list.next;
27831 Объявляет — u32 prev = mem3.aPool[i].u.list.prev;
27832 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
27833 Если ( prev==0 )
27834   Записывает в *pRoot значение next
27835 Иначе
27836   Записывает в mem3.aPool[prev].u.list.next значение next
27838 Если ( next )
27839   Записывает в mem3.aPool[next].u.list.prev значение prev
27841 Записывает в mem3.aPool[i].u.list.next значение 0
27842 Записывает в mem3.aPool[i].u.list.prev значение 0
```

<a id="sym-604927"></a>

## memsys3Unlink

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27849 · function

```
void memsys3Unlink(u32 i)
```

AST · строки 27849–27863

```
27850 Объявляет — u32 size, hash;
27851 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
27852 Вызывает assert( (mem3.aPool[i-1].u.hdr.size4x & 1)==0 )
27853 Вызывает assert( i>=1 )
27854 Записывает в size значение mem3.aPool[i-1].u.hdr.size4x/4
27855 Вызывает assert( size==mem3.aPool[i+size-1].u.hdr.prevSize )
27856 Вызывает assert( size>=2 )
27857 Если ( size <= MX_SMALL )
27858   Вызывает memsys3UnlinkFromList(i, &mem3.aiSmall[size-2])
27859 Иначе
27860   Записывает в hash значение size % N_HASH
27861   Вызывает memsys3UnlinkFromList(i, &mem3.aiHash[hash])
```

<a id="sym-604928"></a>

## memsys3LinkIntoList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27869 · function

```
void memsys3LinkIntoList(u32 i,u32 * pRoot)
```

AST · строки 27869–27877

```
27870 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
27871 Записывает в mem3.aPool[i].u.list.next значение *pRoot
27872 Записывает в mem3.aPool[i].u.list.prev значение 0
27873 Если ( *pRoot )
27874   Записывает в mem3.aPool[*pRoot].u.list.prev значение i
27876 Записывает в *pRoot значение i
```

<a id="sym-604929"></a>

## memsys3Link

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27883 · function

```
void memsys3Link(u32 i)
```

AST · строки 27883–27897

```
27884 Объявляет — u32 size, hash;
27885 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
27886 Вызывает assert( i>=1 )
27887 Вызывает assert( (mem3.aPool[i-1].u.hdr.size4x & 1)==0 )
27888 Записывает в size значение mem3.aPool[i-1].u.hdr.size4x/4
27889 Вызывает assert( size==mem3.aPool[i+size-1].u.hdr.prevSize )
27890 Вызывает assert( size>=2 )
27891 Если ( size <= MX_SMALL )
27892   Вызывает memsys3LinkIntoList(i, &mem3.aiSmall[size-2])
27893 Иначе
27894   Записывает в hash значение size % N_HASH
27895   Вызывает memsys3LinkIntoList(i, &mem3.aiHash[hash])
```

<a id="sym-604930"></a>

## memsys3Enter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27904 · function

```
void memsys3Enter(void)
```

AST · строки 27904–27909

```
27905 Если ( sqlite3GlobalConfig.bMemstat==0 && mem3.mutex==0 )
27906   Записывает в mem3.mutex значение sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MEM)
27908 Вызывает sqlite3_mutex_enter(mem3.mutex)
```

<a id="sym-604931"></a>

## memsys3Leave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27910 · function

```
void memsys3Leave(void)
```

Передаёт управление sqlite3_mutex_leave с аргументами mem3.mutex. Сам вызов записан как отдельная инструкция.

AST · строки 27910–27912

```
27911 Вызывает sqlite3_mutex_leave(mem3.mutex)
```

<a id="sym-604932"></a>

## memsys3OutOfMemory

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27917 · function

```
void memsys3OutOfMemory(int nByte)
```

AST · строки 27917–27926

```
27918 Если ( !mem3.alarmBusy )
27919   Записывает в mem3.alarmBusy значение 1
27920   Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
27921   Вызывает sqlite3_mutex_leave(mem3.mutex)
27922   Вызывает sqlite3_release_memory(nByte)
27923   Вызывает sqlite3_mutex_enter(mem3.mutex)
27924   Записывает в mem3.alarmBusy значение 0
```

<a id="sym-604933"></a>

## memsys3Checkout

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27934 · function

```
void * memsys3Checkout(u32 i,u32 nBlock)
```

AST · строки 27934–27945

```
27935 Объявляет — u32 x;
27936 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
27937 Вызывает assert( i>=1 )
27938 Вызывает assert( mem3.aPool[i-1].u.hdr.size4x/4==nBlock )
27939 Вызывает assert( mem3.aPool[i+nBlock-1].u.hdr.prevSize==nBlock )
27940 Записывает в x значение mem3.aPool[i-1].u.hdr.size4x
27941 Записывает в mem3.aPool[i-1].u.hdr.size4x значение nBlock*4 | 1 | (x&2)
27942 Записывает в mem3.aPool[i+nBlock-1].u.hdr.prevSize значение nBlock
27943 Обновляет mem3.aPool[i+nBlock-1].u.hdr.size4x операцией |= с 2
27944 Возвращает &mem3.aPool[i]
```

<a id="sym-604934"></a>

## memsys3FromKeyBlk

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27952 · function

```
void * memsys3FromKeyBlk(u32 nBlock)
```

AST · строки 27952–27979

```
27953 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
27954 Вызывает assert( mem3.szKeyBlk>=nBlock )
27955 Если ( nBlock>=mem3.szKeyBlk-1 )
27957   Объявляет — void *p = memsys3Checkout(mem3.iKeyBlk, mem3.szKeyBlk);
27958   Записывает в mem3.iKeyBlk значение 0
27959   Записывает в mem3.szKeyBlk значение 0
27960   Записывает в mem3.mnKeyBlk значение 0
27961   Возвращает p
27962 Иначе
27964   Объявляет — u32 newi, x;
27965   Записывает в newi значение mem3.iKeyBlk + mem3.szKeyBlk - nBlock
27966   Вызывает assert( newi > mem3.iKeyBlk+1 )
27967   Записывает в mem3.aPool[mem3.iKeyBlk+mem3.szKeyBlk-1].u.hdr.prevSize значение nBlock
27968   Обновляет mem3.aPool[mem3.iKeyBlk+mem3.szKeyBlk-1].u.hdr.size4x операцией |= с 2
27969   Записывает в mem3.aPool[newi-1].u.hdr.size4x значение nBlock*4 + 1
27970   Обновляет mem3.szKeyBlk операцией -= с nBlock
27971   Записывает в mem3.aPool[newi-1].u.hdr.prevSize значение mem3.szKeyBlk
27972   Записывает в x значение mem3.aPool[mem3.iKeyBlk-1].u.hdr.size4x & 2
27973   Записывает в mem3.aPool[mem3.iKeyBlk-1].u.hdr.size4x значение mem3.szKeyBlk*4 | x
27974   Если ( mem3.szKeyBlk < mem3.mnKeyBlk )
27975     Записывает в mem3.mnKeyBlk значение mem3.szKeyBlk
27977   Возвращает (void*)&mem3.aPool[newi]
```

<a id="sym-604935"></a>

## memsys3Merge

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 27997 · function

```
void memsys3Merge(u32 * pRoot)
```

AST · строки 27997–28027

```
27998 Объявляет — u32 iNext, prev, size, i, x;
28000 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
28001 Цикл — for(i=*pRoot; i>0; i=iNext)
28002   Записывает в iNext значение mem3.aPool[i].u.list.next
28003   Записывает в size значение mem3.aPool[i-1].u.hdr.size4x
28004   Вызывает assert( (size&1)==0 )
28005   Если ( (size&2)==0 )
28006     Вызывает memsys3UnlinkFromList(i, pRoot)
28007     Вызывает assert( i > mem3.aPool[i-1].u.hdr.prevSize )
28008     Записывает в prev значение i - mem3.aPool[i-1].u.hdr.prevSize
28009     Если ( prev==iNext )
28010       Записывает в iNext значение mem3.aPool[prev].u.list.next
28012     Вызывает memsys3Unlink(prev)
28013     Записывает в size значение i + size/4 - prev
28014     Записывает в x значение mem3.aPool[prev-1].u.hdr.size4x & 2
28015     Записывает в mem3.aPool[prev-1].u.hdr.size4x значение size*4 | x
28016     Записывает в mem3.aPool[prev+size-1].u.hdr.prevSize значение size
28017     Вызывает memsys3Link(prev)
28018     Записывает в i значение prev
28019   Иначе
28020     Обновляет size операцией /= с 4
28022   Если ( size>mem3.szKeyBlk )
28023     Записывает в mem3.iKeyBlk значение i
28024     Записывает в mem3.szKeyBlk значение size
```

<a id="sym-604936"></a>

## memsys3MallocUnsafe

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28036 · function

```
void * memsys3MallocUnsafe(int nByte)
```

AST · строки 28036–28110

```
28037 Объявляет — u32 i;
28038 Объявляет — u32 nBlock;
28039 Объявляет — u32 toFree;
28041 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
28042 Вызывает assert( sizeof(Mem3Block)==8 )
28043 Если ( nByte<=12 )
28044   Записывает в nBlock значение 2
28045 Иначе
28046   Записывает в nBlock значение (nByte + 11)/8
28048 Вызывает assert( nBlock>=2 )
28055 Если ( nBlock <= MX_SMALL )
28056   Записывает в i значение mem3.aiSmall[nBlock-2]
28057   Если ( i>0 )
28058     Вызывает memsys3UnlinkFromList(i, &mem3.aiSmall[nBlock-2])
28059     Возвращает memsys3Checkout(i, nBlock)
28061 Иначе
28062   Объявляет — int hash = nBlock % N_HASH;
28063   Цикл — for(i=mem3.aiHash[hash]; i>0; i=mem3.aPool[i].u.list.next)
28064     Если ( mem3.aPool[i-1].u.hdr.size4x/4==nBlock )
28065       Вызывает memsys3UnlinkFromList(i, &mem3.aiHash[hash])
28066       Возвращает memsys3Checkout(i, nBlock)
28075 Если ( mem3.szKeyBlk>=nBlock )
28076   Возвращает memsys3FromKeyBlk(nBlock)
28087 Цикл — for(toFree=nBlock*16; toFree<(mem3.nPool*16); toFree *= 2)
28088   Вызывает memsys3OutOfMemory(toFree)
28089   Если ( mem3.iKeyBlk )
28090     Вызывает memsys3Link(mem3.iKeyBlk)
28091     Записывает в mem3.iKeyBlk значение 0
28092     Записывает в mem3.szKeyBlk значение 0
28094   Цикл — for(i=0; i<N_HASH; i++)
28095     Вызывает memsys3Merge(&mem3.aiHash[i])
28097   Цикл — for(i=0; i<MX_SMALL-1; i++)
28098     Вызывает memsys3Merge(&mem3.aiSmall[i])
28100   Если ( mem3.szKeyBlk )
28101     Вызывает memsys3Unlink(mem3.iKeyBlk)
28102     Если ( mem3.szKeyBlk>=nBlock )
28103       Возвращает memsys3FromKeyBlk(nBlock)
28109 Возвращает 0
```

<a id="sym-604937"></a>

## memsys3FreeUnsafe

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28118 · function

```
void memsys3FreeUnsafe(void * pOld)
```

AST · строки 28118–28152

```
28119 Объявляет — Mem3Block *p = (Mem3Block*)pOld;
28120 Объявляет — int i;
28121 Объявляет — u32 size, x;
28122 Вызывает assert( sqlite3_mutex_held(mem3.mutex) )
28123 Вызывает assert( p>mem3.aPool && p<&mem3.aPool[mem3.nPool] )
28124 Записывает в i значение p - mem3.aPool
28125 Вызывает assert( (mem3.aPool[i-1].u.hdr.size4x&1)==1 )
28126 Записывает в size значение mem3.aPool[i-1].u.hdr.size4x/4
28127 Вызывает assert( i+size<=mem3.nPool+1 )
28128 Обновляет mem3.aPool[i-1].u.hdr.size4x операцией &= с ~1
28129 Записывает в mem3.aPool[i+size-1].u.hdr.prevSize значение size
28130 Обновляет mem3.aPool[i+size-1].u.hdr.size4x операцией &= с ~2
28131 Вызывает memsys3Link(i)
28134 Если ( mem3.iKeyBlk )
28135   Цикл с условием — while( (mem3.aPool[mem3.iKeyBlk-1].u.hdr.size4x&2)==0 )
28136     Записывает в size значение mem3.aPool[mem3.iKeyBlk-1].u.hdr.prevSize
28137     Обновляет mem3.iKeyBlk операцией -= с size
28138     Обновляет mem3.szKeyBlk операцией += с size
28139     Вызывает memsys3Unlink(mem3.iKeyBlk)
28140     Записывает в x значение mem3.aPool[mem3.iKeyBlk-1].u.hdr.size4x & 2
28141     Записывает в mem3.aPool[mem3.iKeyBlk-1].u.hdr.size4x значение mem3.szKeyBlk*4 | x
28142     Записывает в mem3.aPool[mem3.iKeyBlk+mem3.szKeyBlk-1].u.hdr.prevSize значение mem3.szKeyBlk
28144   Записывает в x значение mem3.aPool[mem3.iKeyBlk-1].u.hdr.size4x & 2
28145   Цикл с условием — while( (mem3.aPool[mem3.iKeyBlk+mem3.szKeyBlk-1].u.hdr.size4x&1)==0 )
28146     Вызывает memsys3Unlink(mem3.iKeyBlk+mem3.szKeyBlk)
28147     Обновляет mem3.szKeyBlk операцией += с mem3.aPool[mem3.iKeyBlk+mem3.szKeyBlk-1].u.hdr.size4x/4
28148     Записывает в mem3.aPool[mem3.iKeyBlk-1].u.hdr.size4x значение mem3.szKeyBlk*4 | x
28149     Записывает в mem3.aPool[mem3.iKeyBlk+mem3.szKeyBlk-1].u.hdr.prevSize значение mem3.szKeyBlk
```

<a id="sym-604938"></a>

## memsys3Size

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28159 · function

```
int memsys3Size(void * p)
```

AST · строки 28159–28165

```
28160 Объявляет — Mem3Block *pBlock;
28161 Вызывает assert( p!=0 )
28162 Записывает в pBlock значение (Mem3Block*)p
28163 Вызывает assert( (pBlock[-1].u.hdr.size4x&1)!=0 )
28164 Возвращает (pBlock[-1].u.hdr.size4x&~3)*2 - 4
```

<a id="sym-604939"></a>

## memsys3Roundup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28170 · function

```
int memsys3Roundup(int n)
```

AST · строки 28170–28176

```
28171 Если ( n<=12 )
28172   Возвращает 12
28173 Иначе
28174   Возвращает ((n+11)&~7) - 4
```

<a id="sym-604940"></a>

## memsys3Malloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28181 · function

```
void * memsys3Malloc(int nBytes)
```

AST · строки 28181–28188

```
28182 Объявляет — sqlite3_int64 *p;
28183 Вызывает assert( nBytes>0 )
28184 Вызывает memsys3Enter()
28185 Записывает в p значение memsys3MallocUnsafe(nBytes)
28186 Вызывает memsys3Leave()
28187 Возвращает (void*)p
```

<a id="sym-604941"></a>

## memsys3Free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28193 · function

```
void memsys3Free(void * pPrior)
```

AST · строки 28193–28198

```
28194 Вызывает assert( pPrior )
28195 Вызывает memsys3Enter()
28196 Вызывает memsys3FreeUnsafe(pPrior)
28197 Вызывает memsys3Leave()
```

<a id="sym-604942"></a>

## memsys3Realloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28203 · function

```
void * memsys3Realloc(void * pPrior,int nBytes)
```

AST · строки 28203–28229

```
28204 Объявляет — int nOld;
28205 Объявляет — void *p;
28206 Если ( pPrior==0 )
28207   Возвращает sqlite3_malloc(nBytes)
28209 Если ( nBytes<=0 )
28210   Вызывает sqlite3_free(pPrior)
28211   Возвращает 0
28213 Записывает в nOld значение memsys3Size(pPrior)
28214 Если ( nBytes<=nOld && nBytes>=nOld-128 )
28215   Возвращает pPrior
28217 Вызывает memsys3Enter()
28218 Записывает в p значение memsys3MallocUnsafe(nBytes)
28219 Если ( p )
28220   Если ( nOld<nBytes )
28221     Вызывает memcpy(p, pPrior, nOld)
28222   Иначе
28223     Вызывает memcpy(p, pPrior, nBytes)
28225   Вызывает memsys3FreeUnsafe(pPrior)
28227 Вызывает memsys3Leave()
28228 Возвращает p
```

<a id="sym-604943"></a>

## memsys3Init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28234 · function

```
int memsys3Init(void * NotUsed)
```

AST · строки 28234–28254

```
28235 Вызывает UNUSED_PARAMETER(NotUsed)
28236 Если ( !sqlite3GlobalConfig.pHeap )
28237   Возвращает SQLITE_ERROR
28241 Вызывает assert( sizeof(Mem3Block)==8 )
28242 Записывает в mem3.aPool значение (Mem3Block *)sqlite3GlobalConfig.pHeap
28243 Записывает в mem3.nPool значение (sqlite3GlobalConfig.nHeap / sizeof(Mem3Block)) - 2
28246 Записывает в mem3.szKeyBlk значение mem3.nPool
28247 Записывает в mem3.mnKeyBlk значение mem3.szKeyBlk
28248 Записывает в mem3.iKeyBlk значение 1
28249 Записывает в mem3.aPool[0].u.hdr.size4x значение (mem3.szKeyBlk<<2) + 2
28250 Записывает в mem3.aPool[mem3.nPool].u.hdr.prevSize значение mem3.nPool
28251 Записывает в mem3.aPool[mem3.nPool].u.hdr.size4x значение 1
28253 Возвращает SQLITE_OK
```

<a id="sym-604944"></a>

## memsys3Shutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28259 · function

```
void memsys3Shutdown(void * NotUsed)
```

AST · строки 28259–28263

```
28260 Вызывает UNUSED_PARAMETER(NotUsed)
28261 Записывает в mem3.mutex значение 0
28262 Завершает вызов без значения
```

<a id="sym-604945"></a>

## sqlite3Memsys3Dump

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28271 · function

```
SQLITE_PRIVATE void sqlite3Memsys3Dump(const char * zFilename)
```

AST · строки 28271–28342

```
28272 Ветка препроцессора — #ifdef SQLITE_DEBUG
28273   Объявляет — FILE *out;
28274   Объявляет — u32 i, j;
28275   Объявляет — u32 size;
28276   Если ( zFilename==0 || zFilename[0]==0 )
28277     Записывает в out значение stdout
28278   Иначе
28279     Записывает в out значение fopen(zFilename, "w")
28280     Если ( out==0 )
28281       Вызывает fprintf(stderr, "** Unable to output memory debug output log: %s **\n", zFilename)
28283       Завершает вызов без значения
28286   Вызывает memsys3Enter()
28287   Вызывает fprintf(out, "CHUNKS:\n")
28288   Цикл — for(i=1; i<=mem3.nPool; i+=size/4)
28289     Записывает в size значение mem3.aPool[i-1].u.hdr.size4x
28290     Если ( size/4<=1 )
28291       Вызывает fprintf(out, "%p size error\n", &mem3.aPool[i])
28292       Вызывает assert( 0 )
28293       Выходит из ближайшего цикла или switch — break;
28295     Если ( (size&1)==0 && mem3.aPool[i+size/4-1].u.hdr.prevSize!=size/4 )
28296       Вызывает fprintf(out, "%p tail size does not match\n", &mem3.aPool[i])
28297       Вызывает assert( 0 )
28298       Выходит из ближайшего цикла или switch — break;
28300     Если ( ((mem3.aPool[i+size/4-1].u.hdr.size4x&2)>>1)!=(size&1) )
28301       Вызывает fprintf(out, "%p tail checkout bit is incorrect\n", &mem3.aPool[i])
28302       Вызывает assert( 0 )
28303       Выходит из ближайшего цикла или switch — break;
28305     Если ( size&1 )
28306       Вызывает fprintf(out, "%p %6d bytes checked out\n", &mem3.aPool[i], (size/4)*8-8)
28307     Иначе
28308       Вызывает fprintf(out, "%p %6d bytes free%s\n", &mem3.aPool[i], (size/4)*8-8, i==mem3.iKeyBlk ? " **key**" : "")
28312   Цикл — for(i=0; i<MX_SMALL-1; i++)
28313     Если ( mem3.aiSmall[i]==0 )
28313       Переходит к следующей итерации — continue;
28314     Вызывает fprintf(out, "small(%2d):", i)
28315     Цикл — for(j = mem3.aiSmall[i]; j>0; j=mem3.aPool[j].u.list.next)
28316       Вызывает fprintf(out, " %p(%d)", &mem3.aPool[j], (mem3.aPool[j-1].u.hdr.size4x/4)*8-8)
28319     Вызывает fprintf(out, "\n")
28321   Цикл — for(i=0; i<N_HASH; i++)
28322     Если ( mem3.aiHash[i]==0 )
28322       Переходит к следующей итерации — continue;
28323     Вызывает fprintf(out, "hash(%2d):", i)
28324     Цикл — for(j = mem3.aiHash[i]; j>0; j=mem3.aPool[j].u.list.next)
28325       Вызывает fprintf(out, " %p(%d)", &mem3.aPool[j], (mem3.aPool[j-1].u.hdr.size4x/4)*8-8)
28328     Вызывает fprintf(out, "\n")
28330   Вызывает fprintf(out, "key=%d\n", mem3.iKeyBlk)
28331   Вызывает fprintf(out, "nowUsed=%d\n", mem3.nPool*8 - mem3.szKeyBlk*8)
28332   Вызывает fprintf(out, "mxUsed=%d\n", mem3.nPool*8 - mem3.mnKeyBlk*8)
28333   Вызывает sqlite3_mutex_leave(mem3.mutex)
28334   Если ( out==stdout )
28335     Вызывает fflush(stdout)
28336   Иначе
28337     Вызывает fclose(out)
28339   Ветка препроцессора — #else
28340     Вызывает UNUSED_PARAMETER(zFilename)
```

<a id="sym-604946"></a>

## sqlite3MemGetMemsys3

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28355 · function

```
SQLITE_PRIVATE const sqlite3_mem_methods * sqlite3MemGetMemsys3(void)
```

Границы Ctags · строки 28355–28367

```
28356 Объявляет — static const sqlite3_mem_methods mempoolMethods = { memsys3Malloc, memsys3Free, memsys3Realloc, memsys3Size, memsys3Roundup, memsys3Init, memsys3Shutdown, 0 };
28366 Возвращает &mempoolMethods
```

<a id="sym-604947"></a>

## memsys5Unlink

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28521 · function

```
void memsys5Unlink(int i,int iLogsize)
```

AST · строки 28521–28537

```
28522 Объявляет — int next, prev;
28523 Вызывает assert( i>=0 && i<mem5.nBlock )
28524 Вызывает assert( iLogsize>=0 && iLogsize<=LOGMAX )
28525 Вызывает assert( (mem5.aCtrl[i] & CTRL_LOGSIZE)==iLogsize )
28527 Записывает в next значение MEM5LINK(i)->next
28528 Записывает в prev значение MEM5LINK(i)->prev
28529 Если ( prev<0 )
28530   Записывает в mem5.aiFreelist[iLogsize] значение next
28531 Иначе
28532   Записывает в MEM5LINK(prev)->next значение next
28534 Если ( next>=0 )
28535   Записывает в MEM5LINK(next)->prev значение prev
```

<a id="sym-604948"></a>

## memsys5Link

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28543 · function

```
void memsys5Link(int i,int iLogsize)
```

AST · строки 28543–28557

```
28544 Объявляет — int x;
28545 Вызывает assert( sqlite3_mutex_held(mem5.mutex) )
28546 Вызывает assert( i>=0 && i<mem5.nBlock )
28547 Вызывает assert( iLogsize>=0 && iLogsize<=LOGMAX )
28548 Вызывает assert( (mem5.aCtrl[i] & CTRL_LOGSIZE)==iLogsize )
28550 Записывает в x значение MEM5LINK(i)->next = mem5.aiFreelist[iLogsize]
28551 Записывает в MEM5LINK(i)->prev значение -1
28552 Если ( x>=0 )
28553   Вызывает assert( x<mem5.nBlock )
28554   Записывает в MEM5LINK(x)->prev значение i
28556 Записывает в mem5.aiFreelist[iLogsize] значение i
```

<a id="sym-604949"></a>

## memsys5Enter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28562 · function

```
void memsys5Enter(void)
```

Передаёт управление sqlite3_mutex_enter с аргументами mem5.mutex. Сам вызов записан как отдельная инструкция.

AST · строки 28562–28564

```
28563 Вызывает sqlite3_mutex_enter(mem5.mutex)
```

<a id="sym-604950"></a>

## memsys5Leave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28565 · function

```
void memsys5Leave(void)
```

Передаёт управление sqlite3_mutex_leave с аргументами mem5.mutex. Сам вызов записан как отдельная инструкция.

AST · строки 28565–28567

```
28566 Вызывает sqlite3_mutex_leave(mem5.mutex)
```

<a id="sym-604951"></a>

## memsys5Size

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28573 · function

```
int memsys5Size(void * p)
```

AST · строки 28573–28580

```
28574 Объявляет — int iSize, i;
28575 Вызывает assert( p!=0 )
28576 Записывает в i значение (int)(((u8 *)p-mem5.zPool)/mem5.szAtom)
28577 Вызывает assert( i>=0 && i<mem5.nBlock )
28578 Записывает в iSize значение mem5.szAtom * (1 << (mem5.aCtrl[i]&CTRL_LOGSIZE))
28579 Возвращает iSize
```

<a id="sym-604952"></a>

## memsys5MallocUnsafe

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28592 · function

```
void * memsys5MallocUnsafe(int nByte)
```

AST · строки 28592–28657

```
28593 Объявляет — int i;
28594 Объявляет — int iBin;
28595 Объявляет — int iFullSz;
28596 Объявляет — int iLogsize;
28599 Вызывает assert( nByte>0 )
28602 Если ( nByte > 0x40000000 )
28602   Возвращает 0
28604 Ветка препроцессора — #if defined(SQLITE_DEBUG) || defined(SQLITE_TEST)
28607   Если ( (u32)nByte>mem5.maxRequest )
28608     Записывает в mem5.maxRequest значение nByte
28614 Цикл — for(iFullSz=mem5.szAtom,iLogsize=0; iFullSz<nByte; iFullSz*=2,iLogsize++)
28620 Цикл — for(iBin=iLogsize; iBin<=LOGMAX && mem5.aiFreelist[iBin]<0; iBin++)
28621 Если ( iBin>LOGMAX )
28622   Вызывает testcase( sqlite3GlobalConfig.xLog!=0 )
28623   Вызывает sqlite3_log(SQLITE_NOMEM, "failed to allocate %u bytes", nByte)
28624   Возвращает 0
28626 Записывает в i значение mem5.aiFreelist[iBin]
28627 Вызывает memsys5Unlink(i, iBin)
28628 Цикл с условием — while( iBin>iLogsize )
28629   Объявляет — int newSize;
28631   Операция — iBin--
28632   Записывает в newSize значение 1 << iBin
28633   Записывает в mem5.aCtrl[i+newSize] значение CTRL_FREE | iBin
28634   Вызывает memsys5Link(i+newSize, iBin)
28636 Записывает в mem5.aCtrl[i] значение iLogsize
28638 Ветка препроцессора — #if defined(SQLITE_DEBUG) || defined(SQLITE_TEST)
28640   Операция — mem5.nAlloc++
28641   Обновляет mem5.totalAlloc операцией += с iFullSz
28642   Обновляет mem5.totalExcess операцией += с iFullSz - nByte
28643   Операция — mem5.currentCount++
28644   Обновляет mem5.currentOut операцией += с iFullSz
28645   Если ( mem5.maxCount<mem5.currentCount )
28645     Записывает в mem5.maxCount значение mem5.currentCount
28646   Если ( mem5.maxOut<mem5.currentOut )
28646     Записывает в mem5.maxOut значение mem5.currentOut
28649 Ветка препроцессора — #ifdef SQLITE_DEBUG
28652   Вызывает memset(&mem5.zPool[i*mem5.szAtom], 0xAA, iFullSz)
28656 Возвращает (void*)&mem5.zPool[i*mem5.szAtom]
```

<a id="sym-604953"></a>

## memsys5FreeUnsafe

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28662 · function

```
void memsys5FreeUnsafe(void * pOld)
```

AST · строки 28662–28723

```
28663 Объявляет — u32 size, iLogsize;
28664 Объявляет — int iBlock;
28669 Записывает в iBlock значение (int)(((u8 *)pOld-mem5.zPool)/mem5.szAtom)
28672 Вызывает assert( iBlock>=0 && iBlock<mem5.nBlock )
28673 Вызывает assert( ((u8 *)pOld-mem5.zPool)%mem5.szAtom==0 )
28674 Вызывает assert( (mem5.aCtrl[iBlock] & CTRL_FREE)==0 )
28676 Записывает в iLogsize значение mem5.aCtrl[iBlock] & CTRL_LOGSIZE
28677 Записывает в size значение 1<<iLogsize
28678 Вызывает assert( iBlock+size-1<(u32)mem5.nBlock )
28680 Обновляет mem5.aCtrl[iBlock] операцией |= с CTRL_FREE
28681 Обновляет mem5.aCtrl[iBlock+size-1] операцией |= с CTRL_FREE
28683 Ветка препроцессора — #if defined(SQLITE_DEBUG) || defined(SQLITE_TEST)
28684   Вызывает assert( mem5.currentCount>0 )
28685   Вызывает assert( mem5.currentOut>=(size*mem5.szAtom) )
28686   Операция — mem5.currentCount--
28687   Обновляет mem5.currentOut операцией -= с size*mem5.szAtom
28688   Вызывает assert( mem5.currentOut>0 || mem5.currentCount==0 )
28689   Вызывает assert( mem5.currentCount>0 || mem5.currentOut==0 )
28692 Записывает в mem5.aCtrl[iBlock] значение CTRL_FREE | iLogsize
28693 Цикл с условием — while( ALWAYS(iLogsize<LOGMAX) )
28694   Объявляет — int iBuddy;
28695   Если ( (iBlock>>iLogsize) & 1 )
28696     Записывает в iBuddy значение iBlock - size
28697     Вызывает assert( iBuddy>=0 )
28698   Иначе
28699     Записывает в iBuddy значение iBlock + size
28700     Если ( iBuddy>=mem5.nBlock )
28700       Выходит из ближайшего цикла или switch — break;
28702   Если ( mem5.aCtrl[iBuddy]!=(CTRL_FREE | iLogsize) )
28702     Выходит из ближайшего цикла или switch — break;
28703   Вызывает memsys5Unlink(iBuddy, iLogsize)
28704   Операция — iLogsize++
28705   Если ( iBuddy<iBlock )
28706     Записывает в mem5.aCtrl[iBuddy] значение CTRL_FREE | iLogsize
28707     Записывает в mem5.aCtrl[iBlock] значение 0
28708     Записывает в iBlock значение iBuddy
28709   Иначе
28710     Записывает в mem5.aCtrl[iBlock] значение CTRL_FREE | iLogsize
28711     Записывает в mem5.aCtrl[iBuddy] значение 0
28713   Обновляет size операцией *= с 2
28716 Ветка препроцессора — #ifdef SQLITE_DEBUG
28719   Вызывает memset(&mem5.zPool[iBlock*mem5.szAtom], 0x55, size)
28722 Вызывает memsys5Link(iBlock, iLogsize)
```

<a id="sym-604954"></a>

## memsys5Malloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28728 · function

```
void * memsys5Malloc(int nBytes)
```

AST · строки 28728–28736

```
28729 Объявляет — sqlite3_int64 *p = 0;
28730 Если ( nBytes>0 )
28731   Вызывает memsys5Enter()
28732   Записывает в p значение memsys5MallocUnsafe(nBytes)
28733   Вызывает memsys5Leave()
28735 Возвращает (void*)p
```

<a id="sym-604955"></a>

## memsys5Free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28744 · function

```
void memsys5Free(void * pPrior)
```

AST · строки 28744–28749

```
28745 Вызывает assert( pPrior!=0 )
28746 Вызывает memsys5Enter()
28747 Вызывает memsys5FreeUnsafe(pPrior)
28748 Вызывает memsys5Leave()
```

<a id="sym-604956"></a>

## memsys5Realloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28763 · function

```
void * memsys5Realloc(void * pPrior,int nBytes)
```

AST · строки 28763–28782

```
28764 Объявляет — int nOld;
28765 Объявляет — void *p;
28766 Вызывает assert( pPrior!=0 )
28767 Вызывает assert( (nBytes&(nBytes-1))==0 )
28768 Вызывает assert( nBytes>=0 )
28769 Если ( nBytes==0 )
28770   Возвращает 0
28772 Записывает в nOld значение memsys5Size(pPrior)
28773 Если ( nBytes<=nOld )
28774   Возвращает pPrior
28776 Записывает в p значение memsys5Malloc(nBytes)
28777 Если ( p )
28778   Вызывает memcpy(p, pPrior, nOld)
28779   Вызывает memsys5Free(pPrior)
28781 Возвращает p
```

<a id="sym-604957"></a>

## memsys5Roundup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28793 · function

```
int memsys5Roundup(int n)
```

AST · строки 28793–28807

```
28794 Объявляет — int iFullSz;
28795 Если ( n<=mem5.szAtom*2 )
28796   Если ( n<=mem5.szAtom )
28796     Возвращает mem5.szAtom
28797   Возвращает mem5.szAtom*2
28799 Если ( n>0x10000000 )
28800   Если ( n>0x40000000 )
28800     Возвращает 0
28801   Если ( n>0x20000000 )
28801     Возвращает 0x40000000
28802   Возвращает 0x20000000
28804 Цикл — for(iFullSz=mem5.szAtom*8; iFullSz<n; iFullSz *= 4)
28804   Операция — ;
28805 Если ( (iFullSz/2)>=(i64)n )
28805   Возвращает iFullSz/2
28806 Возвращает iFullSz
```

<a id="sym-604958"></a>

## memsys5Log

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28819 · function

```
int memsys5Log(int iValue)
```

AST · строки 28819–28823

```
28820 Объявляет — int iLog;
28821 Цикл — for(iLog=0; (iLog<(int)((sizeof(int)*8)-1)) && (1<<iLog)<iValue; iLog++)
28821   Операция — ;
28822 Возвращает iLog
```

<a id="sym-604959"></a>

## memsys5Init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28831 · function

```
int memsys5Init(void * NotUsed)
```

AST · строки 28831–28884

```
28832 Объявляет — int ii;
28833 Объявляет — int nByte;
28834 Объявляет — u8 *zByte;
28835 Объявляет — int nMinLog;
28836 Объявляет — int iOffset;
28838 Вызывает UNUSED_PARAMETER(NotUsed)
28841 Записывает в mem5.mutex значение 0
28846 Вызывает assert( (sizeof(Mem5Link)&(sizeof(Mem5Link)-1))==0 )
28848 Записывает в nByte значение sqlite3GlobalConfig.nHeap
28849 Записывает в zByte значение (u8*)sqlite3GlobalConfig.pHeap
28850 Вызывает assert( zByte!=0 )
28853 Записывает в nMinLog значение memsys5Log(sqlite3GlobalConfig.mnReq)
28854 Записывает в mem5.szAtom значение (1<<nMinLog)
28855 Цикл с условием — while( (int)sizeof(Mem5Link)>mem5.szAtom )
28856   Записывает в mem5.szAtom значение mem5.szAtom << 1
28859 Записывает в mem5.nBlock значение (nByte / (mem5.szAtom+sizeof(u8)))
28860 Записывает в mem5.zPool значение zByte
28861 Записывает в mem5.aCtrl значение (u8 *)&mem5.zPool[mem5.nBlock*mem5.szAtom]
28863 Цикл — for(ii=0; ii<=LOGMAX; ii++)
28864   Записывает в mem5.aiFreelist[ii] значение -1
28867 Записывает в iOffset значение 0
28868 Цикл — for(ii=LOGMAX; ii>=0; ii--)
28869   Объявляет — int nAlloc = (1<<ii);
28870   Если ( (iOffset+nAlloc)<=mem5.nBlock )
28871     Записывает в mem5.aCtrl[iOffset] значение ii | CTRL_FREE
28872     Вызывает memsys5Link(iOffset, ii)
28873     Обновляет iOffset операцией += с nAlloc
28875   Вызывает assert((iOffset+nAlloc)>mem5.nBlock)
28879 Если ( sqlite3GlobalConfig.bMemstat==0 )
28880   Записывает в mem5.mutex значение sqlite3MutexAlloc(SQLITE_MUTEX_STATIC_MEM)
28883 Возвращает SQLITE_OK
```

<a id="sym-604960"></a>

## memsys5Shutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28889 · function

```
void memsys5Shutdown(void * NotUsed)
```

AST · строки 28889–28893

```
28890 Вызывает UNUSED_PARAMETER(NotUsed)
28891 Записывает в mem5.mutex значение 0
28892 Завершает вызов без значения
```

<a id="sym-604961"></a>

## sqlite3Memsys5Dump

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28900 · function

```
SQLITE_PRIVATE void sqlite3Memsys5Dump(const char * zFilename)
```

AST · строки 28900–28935

```
28901 Объявляет — FILE *out;
28902 Объявляет — int i, j, n;
28903 Объявляет — int nMinLog;
28905 Если ( zFilename==0 || zFilename[0]==0 )
28906   Записывает в out значение stdout
28907 Иначе
28908   Записывает в out значение fopen(zFilename, "w")
28909   Если ( out==0 )
28910     Вызывает fprintf(stderr, "** Unable to output memory debug output log: %s **\n", zFilename)
28912     Завершает вызов без значения
28915 Вызывает memsys5Enter()
28916 Записывает в nMinLog значение memsys5Log(mem5.szAtom)
28917 Цикл — for(i=0; i<=LOGMAX && i+nMinLog<32; i++)
28918   Цикл — for(n=0, j=mem5.aiFreelist[i]; j>=0; j = MEM5LINK(j)->next, n++)
28919   Вызывает fprintf(out, "freelist items of size %d: %d\n", mem5.szAtom << i, n)
28921 Вызывает fprintf(out, "mem5.nAlloc       = %llu\n", mem5.nAlloc)
28922 Вызывает fprintf(out, "mem5.totalAlloc   = %llu\n", mem5.totalAlloc)
28923 Вызывает fprintf(out, "mem5.totalExcess  = %llu\n", mem5.totalExcess)
28924 Вызывает fprintf(out, "mem5.currentOut   = %u\n", mem5.currentOut)
28925 Вызывает fprintf(out, "mem5.currentCount = %u\n", mem5.currentCount)
28926 Вызывает fprintf(out, "mem5.maxOut       = %u\n", mem5.maxOut)
28927 Вызывает fprintf(out, "mem5.maxCount     = %u\n", mem5.maxCount)
28928 Вызывает fprintf(out, "mem5.maxRequest   = %u\n", mem5.maxRequest)
28929 Вызывает memsys5Leave()
28930 Если ( out==stdout )
28931   Вызывает fflush(stdout)
28932 Иначе
28933   Вызывает fclose(out)
```

<a id="sym-604962"></a>

## sqlite3MemGetMemsys5

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 28943 · function

```
SQLITE_PRIVATE const sqlite3_mem_methods * sqlite3MemGetMemsys5(void)
```

Границы Ctags · строки 28943–28955

```
28944 Объявляет — static const sqlite3_mem_methods memsys5Methods = { memsys5Malloc, memsys5Free, memsys5Realloc, memsys5Size, memsys5Roundup, memsys5Init, memsys5Shutdown, 0 };
28954 Возвращает &memsys5Methods
```

<a id="sym-604963"></a>

## checkMutexHeld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29029 · function

```
int checkMutexHeld(sqlite3_mutex * p)
```

AST · строки 29029–29031

```
29030 Возвращает pGlobalMutexMethods->xMutexHeld(((CheckMutex*)p)->mutex)
```

<a id="sym-604964"></a>

## checkMutexNotheld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29032 · function

```
int checkMutexNotheld(sqlite3_mutex * p)
```

AST · строки 29032–29034

```
29033 Возвращает pGlobalMutexMethods->xMutexNotheld(((CheckMutex*)p)->mutex)
```

<a id="sym-604965"></a>

## checkMutexInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29040 · function

```
int checkMutexInit(void)
```

AST · строки 29040–29043

```
29041 Записывает в pGlobalMutexMethods значение sqlite3DefaultMutex()
29042 Возвращает SQLITE_OK
```

<a id="sym-604966"></a>

## checkMutexEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29044 · function

```
int checkMutexEnd(void)
```

AST · строки 29044–29047

```
29045 Записывает в pGlobalMutexMethods значение 0
29046 Возвращает SQLITE_OK
```

<a id="sym-604967"></a>

## checkMutexAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29052 · function

```
sqlite3_mutex * checkMutexAlloc(int iType)
```

AST · строки 29052–29086

```
29053 Объявляет — static CheckMutex staticMutexes[] = { {2, 0}, {3, 0}, {4, 0}, {5, 0}, {6, 0}, {7, 0}, {8, 0}, {9, 0}, {10, 0}, {11, 0}, {12, 0}, {13, 0} };
29058 Объявляет — CheckMutex *p = 0;
29060 Вызывает assert( SQLITE_MUTEX_RECURSIVE==1 && SQLITE_MUTEX_FAST==0 )
29061 Если ( iType<2 )
29062   Записывает в p значение sqlite3MallocZero(sizeof(CheckMutex))
29063   Если ( p==0 )
29063     Возвращает 0
29064   Записывает в p->iType значение iType
29065 Иначе
29066   Ветка препроцессора — #ifdef SQLITE_ENABLE_API_ARMOR
29067     Если ( iType-2>=ArraySize(staticMutexes) )
29068       Операция — (void)SQLITE_MISUSE_BKPT
29069       Возвращает 0
29072   Записывает в p значение &staticMutexes[iType-2]
29075 Если ( p->mutex==0 )
29076   Записывает в p->mutex значение pGlobalMutexMethods->xMutexAlloc(iType)
29077   Если ( p->mutex==0 )
29078     Если ( iType<2 )
29079       Вызывает sqlite3_free(p)
29081     Записывает в p значение 0
29085 Возвращает (sqlite3_mutex*)p
```

<a id="sym-604968"></a>

## checkMutexFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29091 · function

```
void checkMutexFree(sqlite3_mutex * p)
```

AST с фрагментами · строки 29091–29109

```
29092 Вызывает assert( SQLITE_MUTEX_RECURSIVE<2 )
29093 Вызывает assert( SQLITE_MUTEX_FAST<2 )
29094 Вызывает assert( SQLITE_MUTEX_WARNONCONTENTION<2 )
29096 Фрагмент с неоднозначным синтаксисом — #ifdef SQLITE_ENABLE_API_ARMOR if( ((CheckMutex*)p)->iType<2 ) #endif { CheckMutex *pCheck = (CheckMutex*)p; pGlobalMutexMethods->xMutexFree(pCheck->mutex); sqlite3_free(pCheck); } #ifdef SQLITE_ENABLE_API_ARMOR else{ (void)SQLITE_MISUSE_BKPT; } #endif
```

<a id="sym-604969"></a>

## checkMutexEnter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29114 · function

```
void checkMutexEnter(sqlite3_mutex * p)
```

AST · строки 29114–29125

```
29115 Объявляет — CheckMutex *pCheck = (CheckMutex*)p;
29116 Если ( pCheck->iType==SQLITE_MUTEX_WARNONCONTENTION )
29117   Если ( SQLITE_OK==pGlobalMutexMethods->xMutexTry(pCheck->mutex) )
29118     Завершает вызов без значения
29120   Вызывает sqlite3_log(SQLITE_MISUSE, "illegal multi-threaded access to database connection" )
29124 Вызывает pGlobalMutexMethods->xMutexEnter(pCheck->mutex)
```

<a id="sym-604970"></a>

## checkMutexTry

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29130 · function

```
int checkMutexTry(sqlite3_mutex * p)
```

AST · строки 29130–29133

```
29131 Объявляет — CheckMutex *pCheck = (CheckMutex*)p;
29132 Возвращает pGlobalMutexMethods->xMutexTry(pCheck->mutex)
```

<a id="sym-604971"></a>

## checkMutexLeave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29138 · function

```
void checkMutexLeave(sqlite3_mutex * p)
```

AST · строки 29138–29141

```
29139 Объявляет — CheckMutex *pCheck = (CheckMutex*)p;
29140 Вызывает pGlobalMutexMethods->xMutexLeave(pCheck->mutex)
```

<a id="sym-604972"></a>

## multiThreadedCheckMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29143 · function

```
sqlite3_mutex_methods const * multiThreadedCheckMutex(void)
```

AST с фрагментами · строки 29143–29161

```
29144 Объявляет — static const sqlite3_mutex_methods sMutex = { checkMutexInit, checkMutexEnd, checkMutexAlloc, checkMutexFree, checkMutexEnter, checkMutexTry, checkMutexLeave, #ifdef SQLITE_DEBUG checkMutexHeld, checkMutexNotheld #else 0, 0 #endif };
29160 Возвращает &sMutex
```

<a id="sym-604973"></a>

## sqlite3MutexWarnOnContention

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29167 · function

```
SQLITE_PRIVATE void sqlite3MutexWarnOnContention(sqlite3_mutex * p)
```

AST · строки 29167–29173

```
29168 Если ( sqlite3GlobalConfig.mutex.xMutexAlloc==checkMutexAlloc )
29169   Объявляет — CheckMutex *pCheck = (CheckMutex*)p;
29170   Вызывает assert( pCheck->iType==SQLITE_MUTEX_RECURSIVE )
29171   Записывает в pCheck->iType значение SQLITE_MUTEX_WARNONCONTENTION
```

<a id="sym-604974"></a>

## sqlite3MutexInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29179 · function

```
SQLITE_PRIVATE int sqlite3MutexInit(void)
```

AST с фрагментами · строки 29179–29219

```
29180 Объявляет — int rc = SQLITE_OK;
29181 Если ( !sqlite3GlobalConfig.mutex.xMutexAlloc )
29187   Объявляет — sqlite3_mutex_methods const *pFrom;
29188   Объявляет — sqlite3_mutex_methods *pTo = &sqlite3GlobalConfig.mutex;
29190   Если ( sqlite3GlobalConfig.bCoreMutex )
29191     Ветка препроцессора — #ifdef SQLITE_ENABLE_MULTITHREADED_CHECKS
29192       Записывает в pFrom значение multiThreadedCheckMutex()
29193       Ветка препроцессора — #else
29194         Записывает в pFrom значение sqlite3DefaultMutex()
29196   Иначе
29197     Записывает в pFrom значение sqlite3NoopMutex()
29199   Записывает в pTo->xMutexInit значение pFrom->xMutexInit
29200   Записывает в pTo->xMutexEnd значение pFrom->xMutexEnd
29201   Записывает в pTo->xMutexFree значение pFrom->xMutexFree
29202   Записывает в pTo->xMutexEnter значение pFrom->xMutexEnter
29203   Записывает в pTo->xMutexTry значение pFrom->xMutexTry
29204   Записывает в pTo->xMutexLeave значение pFrom->xMutexLeave
29205   Записывает в pTo->xMutexHeld значение pFrom->xMutexHeld
29206   Записывает в pTo->xMutexNotheld значение pFrom->xMutexNotheld
29207   Вызывает sqlite3MemoryBarrier()
29208   Записывает в pTo->xMutexAlloc значение pFrom->xMutexAlloc
29210 Вызывает assert( sqlite3GlobalConfig.mutex.xMutexInit )
29211 Записывает в rc значение sqlite3GlobalConfig.mutex.xMutexInit()
29213 Ветка препроцессора — #ifdef SQLITE_DEBUG
29214   Фрагмент с неоднозначным синтаксисом — GLOBAL(int, mutexIsInit) =
29214   Операция — 1
29217 Вызывает sqlite3MemoryBarrier()
29218 Возвращает rc
```

<a id="sym-604975"></a>

## sqlite3MutexEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29225 · function

```
SQLITE_PRIVATE int sqlite3MutexEnd(void)
```

AST · строки 29225–29236

```
29226 Объявляет — int rc = SQLITE_OK;
29227 Если ( sqlite3GlobalConfig.mutex.xMutexEnd )
29228   Записывает в rc значение sqlite3GlobalConfig.mutex.xMutexEnd()
29231 Ветка препроцессора — #ifdef SQLITE_DEBUG
29232   Вложенное определение — GLOBAL(int, mutexIsInit) = 0;
29235 Возвращает rc
```

<a id="sym-604976"></a>

## sqlite3_mutex_alloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29241 · function

```
SQLITE_API sqlite3_mutex * sqlite3_mutex_alloc(int id)
```

Границы Ctags · строки 29241–29248

```
29242 Ветка препроцессора — #ifndef SQLITE_OMIT_AUTOINIT
29243   Если ( id<=SQLITE_MUTEX_RECURSIVE && sqlite3_initialize() )
29243     Возвращает 0
29244   Если ( id>SQLITE_MUTEX_RECURSIVE && sqlite3MutexInit() )
29244     Возвращает 0
29246 Вызывает assert( sqlite3GlobalConfig.mutex.xMutexAlloc )
29247 Возвращает sqlite3GlobalConfig.mutex.xMutexAlloc(id)
```

<a id="sym-604977"></a>

## sqlite3MutexAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29250 · function

```
SQLITE_PRIVATE sqlite3_mutex * sqlite3MutexAlloc(int id)
```

Границы Ctags · строки 29250–29257

```
29251 Если ( !sqlite3GlobalConfig.bCoreMutex )
29252   Возвращает 0
29254 Объявляет — assert( GLOBAL(int, mutexIsInit) );
29255 Вызывает assert( sqlite3GlobalConfig.mutex.xMutexAlloc )
29256 Возвращает sqlite3GlobalConfig.mutex.xMutexAlloc(id)
```

<a id="sym-604978"></a>

## sqlite3_mutex_free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29262 · function

```
SQLITE_API void sqlite3_mutex_free(sqlite3_mutex * p)
```

AST · строки 29262–29267

```
29263 Если ( p )
29264   Вызывает assert( sqlite3GlobalConfig.mutex.xMutexFree )
29265   Вызывает sqlite3GlobalConfig.mutex.xMutexFree(p)
```

<a id="sym-604979"></a>

## sqlite3_mutex_enter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29273 · function

```
SQLITE_API void sqlite3_mutex_enter(sqlite3_mutex * p)
```

AST · строки 29273–29278

```
29274 Если ( p )
29275   Вызывает assert( sqlite3GlobalConfig.mutex.xMutexEnter )
29276   Вызывает sqlite3GlobalConfig.mutex.xMutexEnter(p)
```

<a id="sym-604980"></a>

## sqlite3_mutex_try

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29284 · function

```
SQLITE_API int sqlite3_mutex_try(sqlite3_mutex * p)
```

AST · строки 29284–29291

```
29285 Объявляет — int rc = SQLITE_OK;
29286 Если ( p )
29287   Вызывает assert( sqlite3GlobalConfig.mutex.xMutexTry )
29288   Возвращает sqlite3GlobalConfig.mutex.xMutexTry(p)
29290 Возвращает rc
```

<a id="sym-604981"></a>

## sqlite3_mutex_leave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29299 · function

```
SQLITE_API void sqlite3_mutex_leave(sqlite3_mutex * p)
```

AST · строки 29299–29304

```
29300 Если ( p )
29301   Вызывает assert( sqlite3GlobalConfig.mutex.xMutexLeave )
29302   Вызывает sqlite3GlobalConfig.mutex.xMutexLeave(p)
```

<a id="sym-604982"></a>

## sqlite3_mutex_held

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29314 · function

```
SQLITE_API int sqlite3_mutex_held(sqlite3_mutex * p)
```

AST · строки 29314–29322

```
29315 Ветка препроцессора — # if defined(__has_feature)
29316   Ветка препроцессора — # if __has_feature(thread_sanitizer)
29317     Записывает в p значение 0
29320 Вызывает assert( p==0 || sqlite3GlobalConfig.mutex.xMutexHeld )
29321 Возвращает p==0 || sqlite3GlobalConfig.mutex.xMutexHeld(p)
```

<a id="sym-604983"></a>

## sqlite3_mutex_notheld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29323 · function

```
SQLITE_API int sqlite3_mutex_notheld(sqlite3_mutex * p)
```

AST · строки 29323–29331

```
29324 Ветка препроцессора — # if defined(__has_feature)
29325   Ветка препроцессора — # if __has_feature(thread_sanitizer)
29326     Записывает в p значение 0
29329 Вызывает assert( p==0 || sqlite3GlobalConfig.mutex.xMutexNotheld )
29330 Возвращает p==0 || sqlite3GlobalConfig.mutex.xMutexNotheld(p)
```

<a id="sym-604984"></a>

## noopMutexInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29375 · function

```
int noopMutexInit(void)
```

AST · строки 29375–29375

```
29375 Возвращает SQLITE_OK
```

<a id="sym-604985"></a>

## noopMutexEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29376 · function

```
int noopMutexEnd(void)
```

AST · строки 29376–29376

```
29376 Возвращает SQLITE_OK
```

<a id="sym-604986"></a>

## noopMutexAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29377 · function

```
sqlite3_mutex * noopMutexAlloc(int id)
```

AST · строки 29377–29380

```
29378 Вызывает UNUSED_PARAMETER(id)
29379 Возвращает (sqlite3_mutex*)8
```

<a id="sym-604987"></a>

## noopMutexFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29381 · function

```
void noopMutexFree(sqlite3_mutex * p)
```

AST · строки 29381–29381

```
29381 Вызывает UNUSED_PARAMETER(p)
29381 Завершает вызов без значения
```

<a id="sym-604988"></a>

## noopMutexEnter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29382 · function

```
void noopMutexEnter(sqlite3_mutex * p)
```

AST · строки 29382–29382

```
29382 Вызывает UNUSED_PARAMETER(p)
29382 Завершает вызов без значения
```

<a id="sym-604989"></a>

## noopMutexTry

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29383 · function

```
int noopMutexTry(sqlite3_mutex * p)
```

AST · строки 29383–29386

```
29384 Вызывает UNUSED_PARAMETER(p)
29385 Возвращает SQLITE_OK
```

<a id="sym-604990"></a>

## noopMutexLeave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29387 · function

```
void noopMutexLeave(sqlite3_mutex * p)
```

AST · строки 29387–29387

```
29387 Вызывает UNUSED_PARAMETER(p)
29387 Завершает вызов без значения
```

<a id="sym-604991"></a>

## sqlite3NoopMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29389 · function

```
SQLITE_PRIVATE sqlite3_mutex_methods const * sqlite3NoopMutex(void)
```

AST · строки 29389–29404

```
29390 Объявляет — static const sqlite3_mutex_methods sMutex = { noopMutexInit, noopMutexEnd, noopMutexAlloc, noopMutexFree, noopMutexEnter, noopMutexTry, noopMutexLeave, 0, 0, };
29403 Возвращает &sMutex
```

<a id="sym-604992"></a>

## debugMutexHeld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29426 · function

```
int debugMutexHeld(sqlite3_mutex * pX)
```

AST · строки 29426–29429

```
29427 Объявляет — sqlite3_debug_mutex *p = (sqlite3_debug_mutex*)pX;
29428 Возвращает p==0 || p->cnt>0
```

<a id="sym-604993"></a>

## debugMutexNotheld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29430 · function

```
int debugMutexNotheld(sqlite3_mutex * pX)
```

AST · строки 29430–29433

```
29431 Объявляет — sqlite3_debug_mutex *p = (sqlite3_debug_mutex*)pX;
29432 Возвращает p==0 || p->cnt==0
```

<a id="sym-604994"></a>

## debugMutexInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29438 · function

```
int debugMutexInit(void)
```

AST · строки 29438–29438

```
29438 Возвращает SQLITE_OK
```

<a id="sym-604995"></a>

## debugMutexEnd

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29439 · function

```
int debugMutexEnd(void)
```

AST · строки 29439–29439

```
29439 Возвращает SQLITE_OK
```

<a id="sym-604996"></a>

## debugMutexAlloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29446 · function

```
sqlite3_mutex * debugMutexAlloc(int id)
```

AST · строки 29446–29472

```
29447 Объявляет — static sqlite3_debug_mutex aStatic[SQLITE_MUTEX_STATIC_VFS3 - 1];
29448 Объявляет — sqlite3_debug_mutex *pNew = 0;
29449 Выбор ветви — switch( id )
29450   Ветка SQLITE_MUTEX_FAST
29451   Ветка SQLITE_MUTEX_RECURSIVE
29452     Записывает в pNew значение sqlite3Malloc(sizeof(*pNew))
29453     Если ( pNew )
29454       Записывает в pNew->id значение id
29455       Записывает в pNew->cnt значение 0
29457     Выходит из ближайшего цикла или switch — break;
29459   Ветка default
29460     Ветка препроцессора — #ifdef SQLITE_ENABLE_API_ARMOR
29461       Если ( id-2<0 || id-2>=ArraySize(aStatic) )
29462         Операция — (void)SQLITE_MISUSE_BKPT
29463         Возвращает 0
29466     Записывает в pNew значение &aStatic[id-2]
29467     Записывает в pNew->id значение id
29468     Выходит из ближайшего цикла или switch — break;
29471 Возвращает (sqlite3_mutex*)pNew
```

<a id="sym-604997"></a>

## debugMutexFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29477 · function

```
void debugMutexFree(sqlite3_mutex * pX)
```

AST · строки 29477–29487

```
29478 Объявляет — sqlite3_debug_mutex *p = (sqlite3_debug_mutex*)pX;
29479 Вызывает assert( p->cnt==0 )
29480 Если ( p->id==SQLITE_MUTEX_RECURSIVE || p->id==SQLITE_MUTEX_FAST )
29481   Вызывает sqlite3_free(p)
29482 Иначе
29483   Ветка препроцессора — #ifdef SQLITE_ENABLE_API_ARMOR
29484     Операция — (void)SQLITE_MISUSE_BKPT
```

<a id="sym-604998"></a>

## debugMutexEnter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29500 · function

```
void debugMutexEnter(sqlite3_mutex * pX)
```

AST · строки 29500–29504

```
29501 Объявляет — sqlite3_debug_mutex *p = (sqlite3_debug_mutex*)pX;
29502 Вызывает assert( p->id==SQLITE_MUTEX_RECURSIVE || debugMutexNotheld(pX) )
29503 Операция — p->cnt++
```

<a id="sym-604999"></a>

## debugMutexTry

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29505 · function

```
int debugMutexTry(sqlite3_mutex * pX)
```

AST · строки 29505–29510

```
29506 Объявляет — sqlite3_debug_mutex *p = (sqlite3_debug_mutex*)pX;
29507 Вызывает assert( p->id==SQLITE_MUTEX_RECURSIVE || debugMutexNotheld(pX) )
29508 Операция — p->cnt++
29509 Возвращает SQLITE_OK
```

<a id="sym-605000"></a>

## debugMutexLeave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 29518 · function

```
void debugMutexLeave(sqlite3_mutex * pX)
```

AST · строки 29518–29523

```
29519 Объявляет — sqlite3_debug_mutex *p = (sqlite3_debug_mutex*)pX;
29520 Вызывает assert( debugMutexHeld(pX) )
29521 Операция — p->cnt--
29522 Вызывает assert( p->id==SQLITE_MUTEX_RECURSIVE || debugMutexNotheld(pX) )
```

