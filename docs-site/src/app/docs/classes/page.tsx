import { CodeBlock } from '@/components/CodeBlock';
import { Box } from 'lucide-react';

export default function ClassesPage() {
  return (
    <div className="fade-in">
      <div className="flex items-center gap-3 mb-6">
        <Box className="w-10 h-10 text-orange-500" />
        <h1 className="text-4xl font-bold">Classes & Structs</h1>
      </div>

      <p className="text-lg text-slate-400 mb-8">
        GucciLang supports both structs for simple data containers and classes for full object-oriented programming.
      </p>

      <h2>Structs</h2>
      <p>Structs are lightweight data structures with named fields:</p>

      <h3>Defining Structs</h3>
      <CodeBlock code={`# Define a struct with typed fields
Person { name String age Int }

# Define more complex structs
Point { x Int y Int }
Rectangle { width Int height Int }
User { name String email String active Boolean }`} />

      <h3>Creating Instances</h3>
      <CodeBlock code={`# Create struct instances
alice = Person { name "Alice" age 30 }
bob = Person { name "Bob" age 25 }

# Access fields
print alice.name  # Alice
print bob.age     # 25`} />

      <h3>Struct Methods</h3>
      <p>Add methods to structs using dot notation:</p>
      <CodeBlock code={`Person { name String age Int }

# Define methods
Person.greet(self) = print "Hi, I'm {self.name}!"

Person.is_adult(self) = self.age >= 18

Person.birthday(self) =
  print "{self.name} is having a birthday!"
  return Person { name self.name age self.age + 1 }

# Use methods
alice = Person { name "Alice" age 30 }
alice.greet           # Hi, I'm Alice!
print alice.is_adult  # true

older = alice.birthday  # Alice is having a birthday!
print older.age         # 31`} />

      <h3>Methods with Parameters</h3>
      <CodeBlock code={`Rectangle { width Int height Int }

Rectangle.area(self) = self.width * self.height
Rectangle.perimeter(self) = 2 * (self.width + self.height)
Rectangle.is_square(self) = self.width == self.height
Rectangle.scale(self, factor) = 
  Rectangle { 
    width self.width * factor 
    height self.height * factor 
  }

rect = Rectangle { width 10 height 5 }
print rect.area        # 50
print rect.perimeter   # 30
print rect.is_square   # false

bigger = rect.scale(2)
print bigger.width     # 20`} />

      <h2>Classes</h2>
      <p>Classes provide full object-oriented programming with inheritance:</p>

      <h3>Defining Classes</h3>
      <CodeBlock code={`class Animal
  name String
  speak(self) = print "..."

class Dog extends Animal
  speak(self) = print "Woof!"

class Cat extends Animal
  speak(self) = print "Meow!"`} />

      <h3>Creating Class Instances</h3>
      <CodeBlock code={`dog = Dog("Rex")
cat = Cat("Whiskers")

print dog.name   # Rex
print cat.name   # Whiskers

dog.speak        # Woof!
cat.speak        # Meow!`} />

      <h3>Inheritance</h3>
      <p>Classes can extend other classes:</p>
      <CodeBlock code={`class Vehicle
  brand String
  speed Int
  
  info(self) = print "{self.brand} going {self.speed} mph"

class Car extends Vehicle
  doors Int
  
  info(self) = print "{self.brand} car with {self.doors} doors"

class Motorcycle extends Vehicle
  info(self) = print "{self.brand} motorcycle"

# Create instances
car = Car("Toyota", 60, 4)
bike = Motorcycle("Honda", 80)

car.info   # Toyota car with 4 doors
bike.info  # Honda motorcycle`} />

      <h2>Practical Examples</h2>

      <h3>Point and Vector</h3>
      <CodeBlock code={`Point { x Int y Int }

Point.distance_from_origin(self) = 
  sqrt(self.x * self.x + self.y * self.y)

Point.add(self, other) = 
  Point { x self.x + other.x y self.y + other.y }

Point.to_string(self) = 
  "({self.x}, {self.y})"

p1 = Point { x 3 y 4 }
p2 = Point { x 1 y 2 }

print p1.distance_from_origin  # 5
print p1.to_string             # (3, 4)

p3 = p1.add(p2)
print p3.to_string             # (4, 6)`} />

      <h3>Bank Account</h3>
      <CodeBlock code={`Account { owner String balance Int }

Account.deposit(self, amount) =
  if amount > 0
    return Account { owner self.owner balance self.balance + amount }
  else
    print "Invalid deposit amount"
    return self

Account.withdraw(self, amount) =
  if amount > self.balance
    print "Insufficient funds!"
    return self
  else
    return Account { owner self.owner balance self.balance - amount }

Account.show(self) = print "{self.owner}: $" + str(self.balance)

# Usage
account = Account { owner "Charlie" balance 1000 }
account.show  # Charlie: $1000

account2 = account.deposit(500)
account2.show  # Charlie: $1500

account3 = account2.withdraw(200)
account3.show  # Charlie: $1300`} />

      <h3>Linked List</h3>
      <CodeBlock code={`Node { value Int next Any }

# Create a linked list
make_list(values) =
  if len(values) == 0
    return null
  head = Node { value values[0] next null }
  current = head
  for i in 1..len(values)
    new_node = Node { value values[i] next null }
    # Note: mutation would need special handling
  return head

# Print list
print_list(node) =
  if node == null
    print "end"
    return
  print node.value
  print_list(node.next)`} />

      <h3>Stack Implementation</h3>
      <CodeBlock code={`Stack { items Array }

Stack.new() = Stack { items [] }

Stack.push(self, item) =
  push(self.items, item)
  return self

Stack.pop(self) =
  if len(self.items) == 0
    return null
  return pop(self.items)

Stack.peek(self) =
  if len(self.items) == 0
    return null
  return self.items[len(self.items) - 1]

Stack.is_empty(self) = len(self.items) == 0

Stack.size(self) = len(self.items)

# Usage
stack = Stack.new()
stack.push(1)
stack.push(2)
stack.push(3)

print stack.peek   # 3
print stack.pop    # 3
print stack.size   # 2`} />

      <div className="mt-8 p-6 bg-slate-900/50 border border-slate-800 rounded-xl">
        <h3 className="text-orange-500 mt-0">Structs vs Classes</h3>
        <table className="w-full text-sm mt-4">
          <thead>
            <tr className="border-b border-slate-700">
              <th className="text-left py-2">Feature</th>
              <th className="text-left py-2">Structs</th>
              <th className="text-left py-2">Classes</th>
            </tr>
          </thead>
          <tbody className="text-slate-300">
            <tr className="border-b border-slate-800/50">
              <td className="py-2">Inheritance</td>
              <td className="py-2 text-red-400">No</td>
              <td className="py-2 text-green-400">Yes</td>
            </tr>
            <tr className="border-b border-slate-800/50">
              <td className="py-2">Methods</td>
              <td className="py-2 text-green-400">Yes</td>
              <td className="py-2 text-green-400">Yes</td>
            </tr>
            <tr className="border-b border-slate-800/50">
              <td className="py-2">Syntax</td>
              <td className="py-2">Inline definition</td>
              <td className="py-2">Block definition</td>
            </tr>
            <tr>
              <td className="py-2">Best for</td>
              <td className="py-2">Data containers</td>
              <td className="py-2">Complex hierarchies</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  );
}
