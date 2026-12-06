import {test} from 'node:test';
import assert from 'node:assert/strict';
import {pathFor,distance,eraseAt,bounded} from '../src/lib/ink.js';
test('single dot preserved',()=>assert.match(pathFor([{x:2,y:3}]),/L 2\.01 3/));
test('empty stroke',()=>assert.equal(pathFor([]),''));
test('distance to line segment',()=>assert.equal(distance({x:5,y:4},{x:0,y:0},{x:10,y:0}),4));
test('eraser removes touched stroke only',()=>{const a={points:[{x:0,y:0},{x:100,y:0}],width:2},b={points:[{x:0,y:100}],width:2};assert.deepEqual(eraseAt([a,b],{x:50,y:4}),[b]);});
test('bounded coordinates',()=>assert.deepEqual(bounded({x:-4,y:900}),{x:0,y:760}));
