/* eslint-disable */
// A simple TypeScript interface
interface Person {
  name: string;
  age: number;
  skills?: string[];
}

// Function with TypeScript features
export function demoTypeScript(): void {
  // console.log('TypeScript is working!');
  
  // Create a person object that conforms to the Person interface
  const person: Person = {
    name: 'John',
    age: 30,
    skills: ['JavaScript', 'TypeScript', 'Vue.js']
  };
  
  // Use type annotations
  const greeting: string = `Hello, ${person.name}! You are ${person.age} years old.`;
  // console.log(greeting);
  
  // Log skills with optional chaining (TypeScript feature)
  if (person.skills?.length) {
    // console.log(`${person.name}'s skills: ${person.skills.join(', ')}`);
  } else {
    // console.log(`${person.name} has no listed skills.`);
  }
  
  // Demonstrate type safety with array methods
  const numbers: number[] = [1, 2, 3, 4, 5];
  const sum: number = numbers.reduce((total, num) => total + num, 0);
  
  // console.log(`Sum of numbers: ${sum}`);
  
  // Demonstrate tuple type (TypeScript-specific feature)
  const userInfo: [string, number, boolean] = ['Jane', 28, true];
  // console.log(`User: ${userInfo[0]}, Age: ${userInfo[1]}, Active: ${userInfo[2]}`);
  
  // Demonstrate enum (TypeScript-specific feature)
  enum Direction {
    Up = 'UP',
    Down = 'DOWN',
    Left = 'LEFT',
    Right = 'RIGHT'
  }
  
  const playerDirection: Direction = Direction.Right;
  // console.log(`Player is moving: ${playerDirection}`);
}

// Export a simple function that can be called from JavaScript
export default demoTypeScript;
