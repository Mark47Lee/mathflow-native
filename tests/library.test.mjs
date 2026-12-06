import test from 'node:test';import assert from 'node:assert/strict';
import {chooseDraft,pageOf,serialWriter} from '../src/lib/library.js';
const decode=v=>{try{return JSON.parse(v)||null}catch{return null}};
test('pending local draft wins',()=>assert.deepEqual(chooseDraft('{"local":1}','{"db":1}',true,decode),{local:1}));
test('database wins after sync',()=>assert.deepEqual(chooseDraft('{"local":1}','{"db":1}',false,decode),{db:1}));
test('invalid database restores legacy copy',()=>assert.deepEqual(chooseDraft('{"local":1}','invalid',false,decode),{local:1}));
test('invalid pending copy does not override database',()=>assert.deepEqual(chooseDraft('invalid','{"db":1}',true,decode),{db:1}));
test('pagination sentinel',()=>{assert.equal(pageOf(Array(51).fill(1)).entries.length,50);assert.equal(pageOf(Array(51)).more,true);assert.equal(pageOf(Array(50)).more,false)});
test('writes serialized, errors do not poison queue',async()=>{let output=[];const write=serialWriter(async n=>{output.push(n);if(n===1)throw Error('test');return n});const a=write(1),b=write(2);await assert.rejects(a);assert.equal(await b,2);assert.deepEqual(output,[1,2]);});
